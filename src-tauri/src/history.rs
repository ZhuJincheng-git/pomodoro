//! Persisted session history.
//!
//! One record is appended for every completed segment (focus blocks and breaks
//! alike) and the newest [`MAX_RECORDS`] entries are kept in
//! `<app_data_dir>/sessions.json`. Records are stored oldest-first on disk; the
//! IPC surface returns and exports them newest-first.
//!
//! The CSV export follows RFC 4180 (`\r\n` row endings, fields containing
//! commas, quotes or newlines are quoted and embedded quotes are doubled).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::engine::{SegmentCompletion, SegmentKind};
use crate::settings::RhythmId;
use crate::store::{self, LoadError};

/// Maximum number of session records kept on disk.
pub const MAX_RECORDS: usize = 5000;

/// Header line of the CSV export.
pub const CSV_HEADER: &str = "id,kind,started_at,ended_at,duration_sec,plan_total_min,rhythm_id";

/// One completed segment, persisted in `sessions.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRecord {
    /// Opaque unique identifier.
    pub id: String,
    /// Kind of the completed segment.
    pub kind: SegmentKind,
    /// ISO-8601 UTC start timestamp with millisecond precision.
    pub started_at: String,
    /// ISO-8601 UTC end timestamp with millisecond precision.
    pub ended_at: String,
    /// Planned duration of the segment, in whole seconds.
    pub duration_sec: u32,
    /// Planned session length in minutes when the record was created.
    pub plan_total_min: u32,
    /// Rhythm used when the record was created.
    pub rhythm_id: RhythmId,
}

/// The on-disk session history.
#[derive(Debug)]
pub struct HistoryStore {
    path: PathBuf,
    /// Oldest record first, matching the file layout.
    records: Vec<SessionRecord>,
}

impl HistoryStore {
    /// Loads the history file, recovering from a missing or corrupt file.
    pub fn load(path: PathBuf) -> Self {
        let mut records = match store::read_json::<Vec<SessionRecord>>(&path) {
            Ok(records) => records,
            Err(LoadError::NotFound) => Vec::new(),
            Err(error) => {
                log::warn!(
                    "failed to load session history from {}: {error}; starting empty",
                    path.display()
                );
                Vec::new()
            }
        };
        if records.len() > MAX_RECORDS {
            let dropped = records.len() - MAX_RECORDS;
            log::warn!(
                "session history at {} has {dropped} record(s) beyond the {MAX_RECORDS} cap; dropping the oldest",
                path.display()
            );
            records.drain(..dropped);
        }
        log::info!("loaded {} session record(s)", records.len());
        Self { path, records }
    }

    /// Path of the backing JSON file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Number of records currently held in memory.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// `true` when no sessions have been recorded yet.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// A copy of the records, newest first.
    pub fn newest_first(&self) -> Vec<SessionRecord> {
        self.records.iter().rev().cloned().collect()
    }

    /// Appends a record, trims to [`MAX_RECORDS`] and persists the result.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the file could not be written.
    pub fn append(&mut self, record: SessionRecord) -> Result<(), String> {
        self.records.push(record);
        self.trim();
        self.persist()
    }

    /// Removes every record and persists the empty history.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the file could not be written.
    pub fn clear(&mut self) -> Result<(), String> {
        self.records.clear();
        self.persist()
    }

    /// Renders the history as an RFC 4180 CSV document (newest first).
    pub fn to_csv(&self) -> String {
        let mut csv = String::new();
        csv.push_str(CSV_HEADER);
        csv.push_str("\r\n");
        for record in self.records.iter().rev() {
            push_csv_field(&mut csv, &record.id);
            csv.push(',');
            push_csv_field(&mut csv, record.kind.as_str());
            csv.push(',');
            push_csv_field(&mut csv, &record.started_at);
            csv.push(',');
            push_csv_field(&mut csv, &record.ended_at);
            csv.push(',');
            csv.push_str(&record.duration_sec.to_string());
            csv.push(',');
            csv.push_str(&record.plan_total_min.to_string());
            csv.push(',');
            push_csv_field(&mut csv, record.rhythm_id.as_str());
            csv.push_str("\r\n");
        }
        csv
    }

    /// Writes the CSV export to `path` and returns the number of data rows.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the file could not be written.
    pub fn export_csv(&self, path: &Path) -> Result<usize, String> {
        let csv = self.to_csv();
        store::write_bytes_atomic(path, csv.as_bytes())?;
        Ok(self.records.len())
    }

    fn trim(&mut self) {
        if self.records.len() > MAX_RECORDS {
            let excess = self.records.len() - MAX_RECORDS;
            self.records.drain(..excess);
        }
    }

    fn persist(&self) -> Result<(), String> {
        store::write_json(&self.path, &self.records)
    }
}

/// Builds a [`SessionRecord`] from an engine completion.
pub fn record_from_completion(
    completion: &SegmentCompletion,
    plan_total_min: u32,
    rhythm_id: RhythmId,
) -> SessionRecord {
    SessionRecord {
        id: new_record_id(completion.ended_at),
        kind: completion.kind,
        started_at: iso_timestamp(completion.started_at),
        ended_at: iso_timestamp(completion.ended_at),
        duration_sec: u32::try_from(completion.duration_ms / 1000).unwrap_or(u32::MAX),
        plan_total_min,
        rhythm_id,
    }
}

/// Formats a wall-clock instant as an ISO-8601 UTC timestamp with millisecond
/// precision, e.g. `2026-12-08T15:42:51.123Z`.
pub fn iso_timestamp(time: SystemTime) -> String {
    let datetime: DateTime<Utc> = time.into();
    datetime.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Generates a unique record id from the completion instant plus a process-wide
/// sequence number (two records can land on the same millisecond).
pub fn new_record_id(now: SystemTime) -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);

    let millis = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{millis}-{sequence}")
}

fn push_csv_field(output: &mut String, field: &str) {
    let needs_quotes =
        field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r');
    if !needs_quotes {
        output.push_str(field);
        return;
    }
    output.push('"');
    for character in field.chars() {
        if character == '"' {
            output.push('"');
        }
        output.push(character);
    }
    output.push('"');
}

#[cfg(test)]
mod tests {
    use super::{
        CSV_HEADER, HistoryStore, MAX_RECORDS, SessionRecord, iso_timestamp, new_record_id,
    };
    use crate::engine::SegmentKind;
    use crate::settings::RhythmId;
    use crate::store::TempDir;
    use std::fs;
    use std::time::{Duration, SystemTime};

    fn record(id: &str, kind: SegmentKind, duration_sec: u32) -> SessionRecord {
        SessionRecord {
            id: id.to_string(),
            kind,
            started_at: "2026-12-08T10:00:00.000Z".to_string(),
            ended_at: "2026-12-08T10:25:00.000Z".to_string(),
            duration_sec,
            plan_total_min: 60,
            rhythm_id: RhythmId::Std,
        }
    }

    fn empty_store(directory: &TempDir) -> HistoryStore {
        HistoryStore {
            path: directory.path().join("sessions.json"),
            records: Vec::new(),
        }
    }

    #[test]
    fn timestamps_are_iso_8601_utc_with_milliseconds() {
        let time = SystemTime::UNIX_EPOCH + Duration::from_millis(1_700_000_000_123);
        assert_eq!(iso_timestamp(time), "2023-11-14T22:13:20.123Z");
    }

    #[test]
    fn record_ids_are_unique() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let first = new_record_id(now);
        let second = new_record_id(now);
        assert_ne!(first, second);
    }

    #[test]
    fn append_persists_and_lists_newest_first() {
        let directory = TempDir::new("history-append");
        let path = directory.path().join("sessions.json");
        let mut store = HistoryStore::load(path.clone());

        store
            .append(record("one", SegmentKind::Focus, 1500))
            .expect("append should succeed");
        store
            .append(record("two", SegmentKind::ShortBreak, 300))
            .expect("append should succeed");

        assert_eq!(store.len(), 2);
        let listed = store.newest_first();
        assert_eq!(listed[0].id, "two");
        assert_eq!(listed[1].id, "one");

        let reloaded = HistoryStore::load(path);
        assert_eq!(reloaded.len(), 2);
        assert_eq!(reloaded.newest_first()[0].id, "two");
    }

    #[test]
    fn clear_removes_every_record() {
        let directory = TempDir::new("history-clear");
        let mut store = empty_store(&directory);
        store
            .append(record("one", SegmentKind::Focus, 1500))
            .expect("append should succeed");
        store.clear().expect("clear should succeed");
        assert!(store.is_empty());
        assert!(store.newest_first().is_empty());
    }

    #[test]
    fn history_is_capped_to_the_newest_records() {
        let directory = TempDir::new("history-trim");
        let mut store = empty_store(&directory);
        for index in 0..MAX_RECORDS + 7 {
            store
                .records
                .push(record(&format!("record-{index}"), SegmentKind::Focus, 1500));
        }

        store.trim();

        assert_eq!(store.len(), MAX_RECORDS);
        assert_eq!(
            store.records.first().map(|r| r.id.as_str()),
            Some("record-7")
        );
        let last = format!("record-{}", MAX_RECORDS + 6);
        assert_eq!(
            store.records.last().map(|r| r.id.as_str()),
            Some(last.as_str())
        );
    }

    #[test]
    fn loading_trims_an_oversized_file() {
        let directory = TempDir::new("history-load-trim");
        let path = directory.path().join("sessions.json");
        let records: Vec<SessionRecord> = (0..MAX_RECORDS + 2)
            .map(|index| record(&format!("id-{index}"), SegmentKind::Focus, 1500))
            .collect();
        fs::write(
            &path,
            serde_json::to_vec(&records).expect("fixture should serialise"),
        )
        .expect("fixture should be writable");

        let store = HistoryStore::load(path);
        assert_eq!(store.len(), MAX_RECORDS);
        assert_eq!(store.records.first().map(|r| r.id.as_str()), Some("id-2"));
    }

    #[test]
    fn corrupt_history_is_quarantined_and_starts_empty() {
        let directory = TempDir::new("history-corrupt");
        let path = directory.path().join("sessions.json");
        fs::write(&path, b"not a json array").expect("fixture should be writable");

        let store = HistoryStore::load(path.clone());
        assert!(store.is_empty());
        assert!(!path.exists());

        let backups = fs::read_dir(directory.path())
            .expect("directory should be readable")
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("sessions.json.corrupt-")
            })
            .count();
        assert_eq!(backups, 1);
    }

    #[test]
    fn csv_has_the_rfc_4180_header_and_escapes_fields() {
        let directory = TempDir::new("history-csv");
        let mut store = empty_store(&directory);
        let mut tricky = record("id,\"quoted\"\nline", SegmentKind::LongBreak, 900);
        tricky.plan_total_min = 120;
        store.append(tricky).expect("append should succeed");

        let csv = store.to_csv();
        let mut lines = csv.split("\r\n");
        assert_eq!(lines.next(), Some(CSV_HEADER));
        let row = lines.next().expect("one data row");
        assert!(
            row.starts_with("\"id,\"\"quoted\"\"\nline\""),
            "row was {row:?}"
        );
        assert!(row.contains(",longBreak,"));
        assert!(row.contains(",900,120,std"));
        assert_eq!(lines.next(), Some(""));
    }

    #[test]
    fn export_writes_the_csv_and_returns_the_row_count() {
        let directory = TempDir::new("history-export");
        let mut store = empty_store(&directory);
        store
            .append(record("one", SegmentKind::Focus, 1500))
            .expect("first append should succeed");
        store
            .append(record("two", SegmentKind::LongBreak, 900))
            .expect("second append should succeed");

        let export_path = directory.path().join("export").join("sessions.csv");
        let rows = store
            .export_csv(&export_path)
            .expect("export should succeed");
        assert_eq!(rows, 2);

        let contents = fs::read_to_string(&export_path).expect("export should be readable");
        assert!(contents.starts_with(CSV_HEADER));
        // Newest first: the long break record appears before the focus record.
        let long_break = contents
            .find("two")
            .expect("newest record should be present");
        let focus = contents
            .find("one")
            .expect("oldest record should be present");
        assert!(long_break < focus);
        assert!(contents.ends_with("\r\n"));
    }

    #[test]
    fn missing_history_file_loads_empty() {
        let directory = TempDir::new("history-missing");
        let store = HistoryStore::load(directory.path().join("sessions.json"));
        assert!(store.is_empty());
    }
}
