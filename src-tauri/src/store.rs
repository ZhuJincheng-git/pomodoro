//! Small atomic JSON persistence helpers.
//!
//! Orbit keeps exactly two JSON documents. Both are written with the same
//! crash-safe pattern: serialise to `<file>.tmp`, flush it to disk, then rename
//! it over the target. On Windows `fs::rename` replaces the destination, so a
//! reader never observes a half-written file.
//!
//! A file that does not parse as the expected type is never fatal: it is moved
//! aside as `<file>.corrupt-<timestamp>` and the caller continues with defaults.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Why [`read_json`] could not produce a value.
#[derive(Debug)]
pub enum LoadError {
    /// The file does not exist yet (first run).
    NotFound,
    /// The file exists but does not contain valid JSON for the target type.
    /// It has been moved to the reported backup location when that was possible.
    Corrupt {
        /// Where the corrupt file was moved to, if the move succeeded.
        backup: Option<PathBuf>,
    },
    /// The file exists but could not be read.
    Io(io::Error),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => formatter.write_str("file does not exist"),
            Self::Corrupt { backup: Some(path) } => {
                write!(
                    formatter,
                    "file is corrupt (moved aside to {})",
                    path.display()
                )
            }
            Self::Corrupt { backup: None } => formatter.write_str("file is corrupt"),
            Self::Io(error) => write!(formatter, "file could not be read: {error}"),
        }
    }
}

/// Reads a JSON document from `path`.
///
/// A missing file is reported as [`LoadError::NotFound`]; an unparsable file is
/// quarantined and reported as [`LoadError::Corrupt`].
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, LoadError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Err(LoadError::NotFound),
        Err(error) => return Err(LoadError::Io(error)),
    };

    // Tolerate a UTF-8 BOM: files restored from backups or hand-edited by users
    // are often saved by Windows editors that prepend one, and serde_json would
    // otherwise treat the document as corrupt.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);

    serde_json::from_slice(bytes).map_err(|error| {
        let backup = quarantine(path);
        match &backup {
            Some(backup) => log::warn!(
                "{} is corrupt ({error}); moved aside to {}",
                path.display(),
                backup.display()
            ),
            None => log::warn!(
                "{} is corrupt ({error}); the file could not be moved aside",
                path.display()
            ),
        }
        LoadError::Corrupt { backup }
    })
}

/// Serialises `value` and atomically replaces `path` with it.
pub fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(value)
        .map_err(|error| format!("failed to serialise {}: {error}", path.display()))?;
    bytes.push(b'\n');
    write_bytes_atomic(path, &bytes)
}

/// Atomically replaces `path` with `bytes`.
///
/// The data is written to `<file>.tmp` first and flushed before the rename, so a
/// crash during the write leaves the previous file intact.
pub fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
    }

    let temporary = temporary_path(path);
    let write_result = (|| -> io::Result<()> {
        let mut file = File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()
    })();
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(format!("failed to write {}: {error}", path.display()));
    }

    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(format!("failed to replace {}: {error}", path.display()));
    }

    Ok(())
}

/// Moves a corrupt file aside so that the next write starts from a clean slate.
///
/// Returns the backup path when the move succeeded.
pub fn quarantine(path: &Path) -> Option<PathBuf> {
    let file_name = path.file_name()?.to_string_lossy();
    let timestamp = chrono::Utc::now().format("%Y%m%dT%H%M%S%.3fZ");
    let backup = path.with_file_name(format!("{file_name}.corrupt-{timestamp}"));
    match fs::rename(path, &backup) {
        Ok(()) => Some(backup),
        Err(error) => {
            log::warn!("failed to move {} aside: {error}", path.display());
            None
        }
    }
}

fn temporary_path(path: &Path) -> PathBuf {
    match path.file_name() {
        Some(file_name) => {
            let mut name = file_name.to_os_string();
            name.push(".tmp");
            path.with_file_name(name)
        }
        // A path without a file name is not a normal persistence target; fall
        // back to a sibling temp file rather than panicking.
        None => path.with_extension("tmp"),
    }
}

#[cfg(test)]
pub(crate) struct TempDir {
    path: PathBuf,
}

#[cfg(test)]
impl TempDir {
    pub(crate) fn new(tag: &str) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);

        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("orbit-test-{}-{tag}-{unique}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("failed to create the test directory");
        Self { path }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::{LoadError, TempDir, read_json, write_json};
    use serde::{Deserialize, Serialize};
    use std::fs;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Document {
        name: String,
        count: u32,
    }

    fn document() -> Document {
        Document {
            name: "orbit".to_string(),
            count: 7,
        }
    }

    #[test]
    fn writes_and_reads_json_atomically() {
        let directory = TempDir::new("store-roundtrip");
        let path = directory.path().join("nested").join("document.json");

        write_json(&path, &document()).expect("write should succeed");
        assert!(path.exists());
        // The temporary file must not survive a successful write.
        assert!(!path.with_file_name("document.json.tmp").exists());

        let loaded: Document = read_json(&path).expect("read should succeed");
        assert_eq!(loaded, document());
    }

    #[test]
    fn overwrites_an_existing_document() {
        let directory = TempDir::new("store-overwrite");
        let path = directory.path().join("document.json");

        write_json(&path, &document()).expect("first write should succeed");
        let replacement = Document {
            name: "again".to_string(),
            count: 1,
        };
        write_json(&path, &replacement).expect("second write should succeed");

        let loaded: Document = read_json(&path).expect("read should succeed");
        assert_eq!(loaded, replacement);
    }

    #[test]
    fn missing_file_is_reported_as_not_found() {
        let directory = TempDir::new("store-missing");
        let path = directory.path().join("absent.json");
        match read_json::<Document>(&path) {
            Err(LoadError::NotFound) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn corrupt_file_is_moved_aside() {
        let directory = TempDir::new("store-corrupt");
        let path = directory.path().join("document.json");
        fs::write(&path, b"{ not json at all").expect("fixture should be writable");

        match read_json::<Document>(&path) {
            Err(LoadError::Corrupt {
                backup: Some(backup),
            }) => {
                assert!(backup.exists(), "the corrupt file should be preserved");
                assert!(!path.exists(), "the original file should be gone");
                let contents = fs::read(&backup).expect("backup should be readable");
                assert_eq!(contents, b"{ not json at all");
            }
            other => panic!("expected a quarantined Corrupt error, got {other:?}"),
        }

        // A fresh document can be written to the same path afterwards.
        write_json(&path, &document()).expect("write after recovery should succeed");
        let loaded: Document = read_json(&path).expect("read after recovery should succeed");
        assert_eq!(loaded, document());
    }

    #[test]
    fn corrupt_backup_name_has_a_corrupt_suffix() {
        let directory = TempDir::new("store-corrupt-name");
        let path = directory.path().join("settings.json");
        fs::write(&path, b"[]").expect("fixture should be writable");

        if let Err(LoadError::Corrupt {
            backup: Some(backup),
        }) = read_json::<Document>(&path)
        {
            let file_name = backup
                .file_name()
                .expect("backup should be a file")
                .to_string_lossy()
                .into_owned();
            assert!(file_name.starts_with("settings.json.corrupt-"));
        } else {
            panic!("expected the file to be quarantined");
        }
    }

    #[test]
    fn read_json_tolerates_a_utf8_bom() {
        let dir = TempDir::new("bom");
        let path = dir.path().join("document.json");
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend_from_slice(br#"{ "name": "orbit", "count": 3 }"#);
        fs::write(&path, bytes).expect("fixture should be writable");

        let document: Document = read_json(&path).expect("BOM prefixed JSON should load");
        assert_eq!(
            document,
            Document {
                name: "orbit".to_string(),
                count: 3,
            }
        );
    }
}
