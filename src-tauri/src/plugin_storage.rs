//! Per-plugin key/value storage.
//!
//! Every installed plugin gets its own JSON document at
//! `<app_config_dir>/plugin-data/<id>/storage.json`, holding a `BTreeMap<String,
//! String>`:
//!
//! ```text
//! <app_config_dir>/plugin-data/
//! ├── com.example.rain.json
//! └── com.example.script.json
//! ```
//!
//! The document is written atomically with the same crash-safe pattern as
//! `settings.json` ([`crate::store`]), so a reader never observes a half-written
//! file. A file that cannot be parsed is quarantined as
//! `<id>.json.corrupt-<timestamp>` and the plugin starts with empty storage —
//! exactly like a corrupt settings file. Plugins never share a document: one id
//! can never read or overwrite the data of another id.
//!
//! # Validation
//!
//! - `id`: the usual plugin id shape, `[a-z0-9._-]{1,64}`;
//! - `key`: `[a-z0-9_.-]{1,64}`;
//! - `value`: at most 64 KiB (65536 bytes) of UTF-8;
//! - the compact JSON serialisation of the whole plugin document must stay at or
//!   below 256 KiB (262144 bytes); a mutation that would exceed the limit is
//!   rejected and the stored document is left untouched.
//!
//! Rust performs no type interpretation: the shell and the plugin runtime decide
//! what a value means.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use tauri::AppHandle;

use crate::plugins;
use crate::store::{self, LoadError};

/// Sub-folder of the app config directory that holds the per-plugin documents.
const PLUGIN_DATA_DIR_NAME: &str = "plugin-data";
/// Largest storage key length, in characters.
const STORAGE_KEY_MAX_CHARS: usize = 64;
/// Largest stored value, in bytes (64 KiB).
const MAX_VALUE_BYTES: usize = 64 * 1024;
/// Largest compact JSON document accepted per plugin, in bytes (256 KiB).
const MAX_PLUGIN_STORAGE_BYTES: usize = 256 * 1024;

/// One plugin's key/value document.
pub type PluginData = BTreeMap<String, String>;

/// Resolves `<app_config_dir>/plugin-data/<id>` (the isolated data folder of
/// one plugin) and makes sure it exists.
///
/// Executable plugins receive this folder through `ORBIT_PLUGIN_DATA`; the
/// key/value store lives next to their own files inside the same folder.
///
/// # Errors
///
/// Returns a human readable message when the id is invalid or the folder cannot
/// be created.
pub fn plugin_dir(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    validate_plugin_data_id(id)?;
    let directory = plugin_data_dir(app)?.join(id);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("failed to create {}: {error}", directory.display()))?;
    Ok(directory)
}

/// Resolves `<app_config_dir>/plugin-data` and makes sure it exists.
///
/// # Errors
///
/// Returns a human readable message when the app config directory cannot be
/// resolved or the data folder cannot be created.
pub fn plugin_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = crate::storage_location::data_root(app)?;
    let directory = data_dir.join(PLUGIN_DATA_DIR_NAME);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("failed to create {}: {error}", directory.display()))?;
    Ok(directory)
}

/// Reads one stored value; `None` when the key does not exist.
///
/// # Errors
///
/// Returns a human readable message when `id` / `key` is invalid or the storage
/// file cannot be read.
pub fn get(app: &AppHandle, id: &str, key: &str) -> Result<Option<String>, String> {
    let directory = plugin_data_dir(app)?;
    get_in(&directory, id, key)
}

/// Stores one value, replacing a previous value of the same key.
///
/// # Errors
///
/// Returns a human readable message when `id` / `key` / `value` is invalid, the
/// plugin document would exceed its size limit or the file cannot be written.
pub fn set(app: &AppHandle, id: &str, key: &str, value: &str) -> Result<(), String> {
    let directory = plugin_data_dir(app)?;
    set_in(&directory, id, key, value)
}

/// Deletes one stored value; deleting an absent key is a no-op.
///
/// # Errors
///
/// Returns a human readable message when `id` / `key` is invalid or the file
/// cannot be written.
pub fn delete(app: &AppHandle, id: &str, key: &str) -> Result<(), String> {
    let directory = plugin_data_dir(app)?;
    delete_in(&directory, id, key)
}

/// Lists every key of one plugin, sorted.
///
/// # Errors
///
/// Returns a human readable message when `id` is invalid or the file cannot be
/// read.
pub fn list(app: &AppHandle, id: &str) -> Result<Vec<String>, String> {
    let directory = plugin_data_dir(app)?;
    list_in(&directory, id)
}

/// Deletes every value of one plugin.
///
/// # Errors
///
/// Returns a human readable message when `id` is invalid or the file cannot be
/// written.
pub fn clear(app: &AppHandle, id: &str) -> Result<(), String> {
    let directory = plugin_data_dir(app)?;
    clear_in(&directory, id)
}

/// [`get`] over an explicit data directory (used by the command layer tests).
fn get_in(directory: &Path, id: &str, key: &str) -> Result<Option<String>, String> {
    validate_plugin_data_id(id)?;
    validate_storage_key(key)?;
    let data = load(directory, id)?;
    Ok(data.get(key).cloned())
}

/// [`set`] over an explicit data directory.
fn set_in(directory: &Path, id: &str, key: &str, value: &str) -> Result<(), String> {
    validate_plugin_data_id(id)?;
    validate_storage_key(key)?;
    let bytes = value.len();
    if bytes > MAX_VALUE_BYTES {
        return Err(format!(
            "plugin storage value for {id:?} is {bytes} bytes, more than the {MAX_VALUE_BYTES} byte limit"
        ));
    }
    let mut data = load(directory, id)?;
    data.insert(key.to_string(), value.to_string());
    save(directory, id, &data)
}

/// [`delete`] over an explicit data directory.
fn delete_in(directory: &Path, id: &str, key: &str) -> Result<(), String> {
    validate_plugin_data_id(id)?;
    validate_storage_key(key)?;
    let mut data = load(directory, id)?;
    if data.remove(key).is_none() {
        return Ok(());
    }
    save(directory, id, &data)
}

/// [`list`] over an explicit data directory.
fn list_in(directory: &Path, id: &str) -> Result<Vec<String>, String> {
    validate_plugin_data_id(id)?;
    let data = load(directory, id)?;
    Ok(data.into_keys().collect())
}

/// [`clear`] over an explicit data directory.
fn clear_in(directory: &Path, id: &str) -> Result<(), String> {
    validate_plugin_data_id(id)?;
    save(directory, id, &PluginData::new())
}

/// Path of the storage document of one plugin.
///
/// Every plugin owns a folder (`plugin-data/<id>/`) so scripts writing files
/// through `ORBIT_PLUGIN_DATA` and the key/value store share one isolated
/// namespace instead of a flat file per plugin.
fn data_path(directory: &Path, id: &str) -> PathBuf {
    directory.join(id).join("storage.json")
}

/// Loads one plugin document.
///
/// A missing file is empty storage; a corrupt file is quarantined by
/// [`crate::store::read_json`] and reported as empty so the plugin keeps
/// working instead of failing every command.
fn load(directory: &Path, id: &str) -> Result<PluginData, String> {
    let path = data_path(directory, id);
    match store::read_json::<PluginData>(&path) {
        Ok(data) => Ok(data),
        Err(LoadError::NotFound) => Ok(PluginData::new()),
        Err(LoadError::Corrupt { .. }) => {
            log::warn!(
                "plugin storage {} was corrupt; starting with empty storage",
                path.display()
            );
            Ok(PluginData::new())
        }
        Err(LoadError::Io(error)) => Err(format!(
            "failed to read the storage of plugin {id:?}: {error}"
        )),
    }
}

/// Serialises and atomically writes one plugin document.
///
/// The size check runs against the compact serialisation of the document that is
/// about to be persisted; a rejected write never touches the previous file.
fn save(directory: &Path, id: &str, data: &PluginData) -> Result<(), String> {
    let bytes = serde_json::to_vec(data)
        .map_err(|error| format!("failed to serialise the storage of plugin {id:?}: {error}"))?;
    if bytes.len() > MAX_PLUGIN_STORAGE_BYTES {
        return Err(format!(
            "plugin storage for {id:?} would be {} bytes, more than the {MAX_PLUGIN_STORAGE_BYTES} byte limit",
            bytes.len()
        ));
    }
    let path = data_path(directory, id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
    }
    store::write_json(&path, data)
        .map_err(|error| format!("failed to persist the storage of plugin {id:?}: {error}"))
}

/// Validates a plugin id for storage addressing.
fn validate_plugin_data_id(id: &str) -> Result<(), String> {
    if plugins::is_valid_plugin_id(id) {
        Ok(())
    } else {
        Err(format!(
            "invalid plugin id {id:?}: expected 1..=64 characters from [a-z0-9._-]"
        ))
    }
}

/// `true` when `key` is a valid storage key: 1 to 64 characters from
/// `[a-z0-9_.-]`.
fn is_valid_storage_key(key: &str) -> bool {
    let characters = key.chars().count();
    (1..=STORAGE_KEY_MAX_CHARS).contains(&characters)
        && key.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '.' | '_' | '-')
        })
}

/// Validates a storage key.
fn validate_storage_key(key: &str) -> Result<(), String> {
    if is_valid_storage_key(key) {
        Ok(())
    } else {
        Err(format!(
            "invalid plugin storage key {key:?}: expected 1..={STORAGE_KEY_MAX_CHARS} characters from [a-z0-9_.-]"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_PLUGIN_STORAGE_BYTES, MAX_VALUE_BYTES, PluginData, clear_in, delete_in, get_in,
        is_valid_storage_key, list_in, load, set_in,
    };
    use crate::store::TempDir;
    use std::fs;

    fn directory(tag: &str) -> (TempDir, std::path::PathBuf) {
        let temp = TempDir::new(tag);
        let data = temp.path().join("plugin-data");
        fs::create_dir_all(&data).expect("the data directory should be created");
        (temp, data)
    }

    #[test]
    fn storage_roundtrips_get_set_list_delete_clear() {
        let (_temp, data_dir) = directory("storage-roundtrip");

        assert_eq!(
            get_in(&data_dir, "com.example.rain", "volume").expect("get should succeed"),
            None
        );
        set_in(&data_dir, "com.example.rain", "volume", "40").expect("set should succeed");
        set_in(&data_dir, "com.example.rain", "tone", "pink").expect("set should succeed");
        assert_eq!(
            get_in(&data_dir, "com.example.rain", "volume").expect("get should succeed"),
            Some("40".to_string())
        );
        assert_eq!(
            list_in(&data_dir, "com.example.rain").expect("list should succeed"),
            ["tone", "volume"]
        );

        // Overwriting a key replaces the value.
        set_in(&data_dir, "com.example.rain", "volume", "55").expect("set should succeed");
        assert_eq!(
            get_in(&data_dir, "com.example.rain", "volume").expect("get should succeed"),
            Some("55".to_string())
        );

        delete_in(&data_dir, "com.example.rain", "volume").expect("delete should succeed");
        assert_eq!(
            get_in(&data_dir, "com.example.rain", "volume").expect("get should succeed"),
            None
        );
        // Deleting an absent key is a no-op.
        delete_in(&data_dir, "com.example.rain", "volume").expect("delete should succeed");

        clear_in(&data_dir, "com.example.rain").expect("clear should succeed");
        assert!(
            list_in(&data_dir, "com.example.rain")
                .expect("list should succeed")
                .is_empty()
        );
        // The document exists and is valid JSON after a clear.
        assert!(
            data_dir
                .join("com.example.rain")
                .join("storage.json")
                .exists()
        );
    }

    #[test]
    fn storage_is_isolated_per_plugin() {
        let (_temp, data_dir) = directory("storage-isolation");
        set_in(&data_dir, "com.example.one", "key", "one").expect("set should succeed");
        set_in(&data_dir, "com.example.two", "key", "two").expect("set should succeed");

        assert_eq!(
            get_in(&data_dir, "com.example.one", "key").expect("get should succeed"),
            Some("one".to_string())
        );
        assert_eq!(
            get_in(&data_dir, "com.example.two", "key").expect("get should succeed"),
            Some("two".to_string())
        );
        clear_in(&data_dir, "com.example.one").expect("clear should succeed");
        assert_eq!(
            get_in(&data_dir, "com.example.two", "key").expect("get should succeed"),
            Some("two".to_string())
        );

        // Each plugin has its own file.
        let one: PluginData = serde_json::from_slice(
            &fs::read(data_dir.join("com.example.one").join("storage.json"))
                .expect("file should be readable"),
        )
        .expect("the document should be JSON");
        let two: PluginData = serde_json::from_slice(
            &fs::read(data_dir.join("com.example.two").join("storage.json"))
                .expect("file should be readable"),
        )
        .expect("the document should be JSON");
        assert!(one.is_empty());
        assert_eq!(two.get("key").map(String::as_str), Some("two"));
    }

    #[test]
    fn storage_caps_keys_and_values() {
        let (_temp, data_dir) = directory("storage-caps");
        let plugin = "com.example.caps";

        // The value limit is measured in bytes.
        let at_limit = "a".repeat(MAX_VALUE_BYTES);
        set_in(&data_dir, plugin, "big", &at_limit).expect("a value at the limit is accepted");
        assert_eq!(
            get_in(&data_dir, plugin, "big")
                .expect("get should succeed")
                .map(|value| value.len()),
            Some(MAX_VALUE_BYTES)
        );

        let over_limit = "a".repeat(MAX_VALUE_BYTES + 1);
        let error = set_in(&data_dir, plugin, "too-big", &over_limit)
            .expect_err("an oversized value must be rejected");
        assert!(error.contains("byte limit"), "got {error:?}");
        assert_eq!(
            get_in(&data_dir, plugin, "too-big").expect("get should succeed"),
            None,
            "a rejected write must not be applied"
        );

        // Multi-byte characters count by their UTF-8 byte length.
        let multibyte = "é".repeat(MAX_VALUE_BYTES / 2 + 1);
        let error = set_in(&data_dir, plugin, "multibyte", &multibyte)
            .expect_err("a multi-byte value over the byte limit must be rejected");
        assert!(error.contains("byte limit"), "got {error:?}");

        // The key pattern is validated.
        for key in ["", "Key", "has space", "has/slash", "key!"] {
            let error = set_in(&data_dir, plugin, key, "value")
                .expect_err("an invalid key must be rejected");
            assert!(error.contains("storage key"), "got {error:?}");
        }
        assert!(is_valid_storage_key("a"));
        assert!(is_valid_storage_key(&"a".repeat(64)));
        assert!(!is_valid_storage_key(&"a".repeat(65)));

        // Plugin ids are validated and cannot traverse.
        for id in ["", "Com.Upper", "../escape", "has space", "a/b"] {
            let error = set_in(&data_dir, id, "key", "value")
                .expect_err("an invalid plugin id must be rejected");
            assert!(error.contains("plugin id"), "got {error:?}");
        }
    }

    #[test]
    fn storage_caps_the_total_document_size() {
        let (_temp, data_dir) = directory("storage-total-cap");
        let plugin = "com.example.total";
        let chunk = "a".repeat(MAX_VALUE_BYTES);

        // Each individual value fits; the accumulated document must still stay
        // under the per-plugin limit (the last set is rejected untouched).
        let mut accepted = 0;
        let mut error = None;
        for index in 0..8 {
            match set_in(&data_dir, plugin, &format!("key-{index}"), &chunk) {
                Ok(()) => accepted += 1,
                Err(reason) => {
                    error = Some(reason);
                    break;
                }
            }
        }
        assert!(accepted >= 1, "the first value must fit");
        let error = error.expect("the total size limit should be reached");
        assert!(error.contains("byte limit"), "got {error:?}");

        let stored = load(&data_dir, plugin).expect("the document should load");
        assert_eq!(
            stored.len(),
            accepted,
            "the rejected write must be rolled back"
        );
        let serialised = serde_json::to_vec(&stored).expect("the document should serialise");
        assert!(
            serialised.len() <= MAX_PLUGIN_STORAGE_BYTES,
            "the persisted document must respect the limit"
        );
    }

    #[test]
    fn corrupt_storage_is_quarantined_and_starts_empty() {
        let (_temp, data_dir) = directory("storage-corrupt");
        let plugin_dir = data_dir.join("com.example.rain");
        let path = plugin_dir.join("storage.json");
        fs::create_dir_all(&plugin_dir).expect("the plugin folder should be created");
        fs::write(&path, b"definitely not json").expect("the fixture should be writable");

        assert_eq!(
            get_in(&data_dir, "com.example.rain", "volume")
                .expect("get should recover from a corrupt document"),
            None
        );
        assert!(!path.exists(), "the corrupt document should be moved aside");
        let backups = fs::read_dir(&plugin_dir)
            .expect("the plugin folder should be readable")
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("storage.json.corrupt-")
            })
            .count();
        assert_eq!(backups, 1);

        // New writes work on a clean document.
        set_in(&data_dir, "com.example.rain", "volume", "40").expect("set should succeed");
        assert_eq!(
            get_in(&data_dir, "com.example.rain", "volume").expect("get should succeed"),
            Some("40".to_string())
        );
    }

    #[test]
    fn documents_are_persisted_as_sorted_json_objects() {
        let (_temp, data_dir) = directory("storage-shape");
        set_in(&data_dir, "com.example.rain", "zulu", "1").expect("set should succeed");
        set_in(&data_dir, "com.example.rain", "alpha", "2").expect("set should succeed");

        let text = fs::read_to_string(data_dir.join("com.example.rain").join("storage.json"))
            .expect("the document should be readable");
        let raw: PluginData =
            serde_json::from_str(&text).expect("the document should be a JSON object");
        assert_eq!(
            raw,
            PluginData::from([
                ("alpha".to_string(), "2".to_string()),
                ("zulu".to_string(), "1".to_string()),
            ])
        );
        assert!(
            text.find("alpha") < text.find("zulu"),
            "the document must be persisted in sorted key order"
        );
    }
}
