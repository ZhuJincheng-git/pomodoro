//! User-data folder resolution and relocation.
//!
//! Orbit keeps all user files (settings, history, plugins and plugin data) under
//! one data folder. By default that folder is the platform app-config directory
//! (`%APPDATA%\\com.orbit.pomodoro` on Windows). Two opt-in alternatives are
//! supported:
//!
//! - **Portable**: if an `orbit.portable` marker exists next to the executable,
//!   the data folder is `<exe dir>/data` unless the marker's JSON contains an
//!   absolute `dataDir` override. Moving the portable folder therefore moves the
//!   data with it.
//! - **Custom**: an installed copy can point at any absolute folder through
//!   `storage-location.json` in the default app-config directory. The settings
//!   UI writes this pointer after copying the existing data and restarts.
//!
//! The data folder is resolved before [`crate::state::AppState`] loads, so every
//! later path helper must go through [`data_root`].

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::store;

/// Marker file that turns an executable folder into a portable installation.
pub const PORTABLE_MARKER: &str = "orbit.portable";
/// Pointer written into the default config dir for a custom data folder.
const LOCATION_FILE: &str = "storage-location.json";
/// Default data folder used by portable installations.
const PORTABLE_DATA_FOLDER: &str = "data";
/// Files copied when the data folder is relocated.
const USER_FILES: [&str; 2] = ["settings.json", "sessions.json"];
/// Directories copied when the data folder is relocated.
const USER_DIRS: [&str; 2] = ["plugins", "plugin-data"];

/// How the active data folder was selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageMode {
    /// Platform default app-config directory.
    Default,
    /// User-selected absolute directory from `storage-location.json`.
    Custom,
    /// Next to the portable executable.
    Portable,
}

/// Wire description of the active storage location.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    /// Current data folder (settings, history, plugins, plugin data).
    pub data_dir: String,
    /// Folder resetting to the default/portable location would use.
    pub default_dir: String,
    /// Folder containing the executable.
    pub exe_dir: String,
    /// Why `data_dir` is the active folder.
    pub mode: StorageMode,
}

/// Resolved storage location, cached for the lifetime of the process.
#[derive(Debug, Clone)]
pub struct StorageLocation {
    root: PathBuf,
    default_root: PathBuf,
    exe_dir: PathBuf,
    mode: StorageMode,
}

/// Pointer file written for custom locations.
#[derive(Debug, Deserialize)]
struct LocationPointer {
    #[serde(rename = "dataDir")]
    data_dir: String,
}

/// Portable marker JSON. An empty file is valid and means `<exe>/data`.
#[derive(Debug, Default, Deserialize)]
struct PortableMarker {
    #[serde(default, rename = "dataDir")]
    data_dir: Option<String>,
}

static LOCATION: OnceLock<StorageLocation> = OnceLock::new();

/// Resolves and caches the user-data folder. Must run before any store loads.
///
/// # Errors
///
/// Returns a human readable message when the executable or platform directory
/// cannot be resolved, or the default folder cannot be created.
pub fn init(app: &AppHandle) -> Result<(), String> {
    let location = resolve(app)?;
    LOCATION
        .set(location)
        .map_err(|_| "the storage location was already initialised".to_string())
}

/// The active data folder, falling back to the platform default when called
/// before [`init`] (for example from a unit test helper).
///
/// # Errors
///
/// Returns a human readable message when the fallback directory cannot resolve.
pub fn data_root(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(location) = LOCATION.get() {
        return Ok(location.root.clone());
    }
    default_root(app)
}

/// Whether the app is running as a portable copy.
pub fn is_portable() -> bool {
    LOCATION
        .get()
        .is_some_and(|location| location.mode == StorageMode::Portable)
}

/// Current storage information for the settings UI.
///
/// # Errors
///
/// Returns a human readable message before [`init`] ran.
pub fn info() -> Result<StorageInfo, String> {
    let location = LOCATION
        .get()
        .ok_or_else(|| "the storage location is not initialised".to_string())?;
    Ok(StorageInfo {
        data_dir: location.root.to_string_lossy().into_owned(),
        default_dir: location.default_root.to_string_lossy().into_owned(),
        exe_dir: location.exe_dir.to_string_lossy().into_owned(),
        mode: location.mode,
    })
}

/// Copies the current user data to `target` and points future launches at it.
///
/// The running process keeps the old folder until the shell restarts the app.
///
/// # Errors
///
/// Returns a human readable message when the target path is invalid, already
/// contains Orbit data, is nested inside the current folder, or cannot be
/// written.
pub fn change_data_dir(target: &str) -> Result<(), String> {
    let location = LOCATION
        .get()
        .ok_or_else(|| "the storage location is not initialised".to_string())?;
    let target = normalise_absolute(target)?;
    if same_path(&location.root, &target) {
        return Err("the selected folder is already the data folder".to_string());
    }
    if is_nested(&location.root, &target) {
        return Err("the data folder cannot be inside itself".to_string());
    }
    if same_path(&location.default_root, &target) {
        return reset_data_dir();
    }
    ensure_directory(&target)?;
    if bool_data_present(&target) {
        return Err(
            "the selected folder already contains Orbit data; choose an empty folder".to_string(),
        );
    }
    copy_user_data(&location.root, &target)?;
    match location.mode {
        StorageMode::Portable => write_portable_marker(&location.exe_dir, Some(&target))?,
        StorageMode::Default | StorageMode::Custom => {
            write_location_pointer(&location.default_root, &target)?
        }
    }
    log::info!(
        "user data moved from {} to {} (restart required)",
        location.root.display(),
        target.display()
    );
    Ok(())
}

/// Copies the current user data back to the default/portable folder and removes
/// the custom pointer.
///
/// # Errors
///
/// Returns a human readable message when the fallback folder cannot be written.
pub fn reset_data_dir() -> Result<(), String> {
    let location = LOCATION
        .get()
        .ok_or_else(|| "the storage location is not initialised".to_string())?;
    if location.mode == StorageMode::Default {
        return Ok(());
    }
    let target = &location.default_root;
    if same_path(&location.root, target) {
        return Ok(());
    }
    ensure_directory(target)?;
    copy_user_data(&location.root, target)?;
    match location.mode {
        StorageMode::Portable => write_portable_marker(&location.exe_dir, None)?,
        StorageMode::Custom => remove_location_pointer(&location.default_root)?,
        StorageMode::Default => {}
    }
    log::info!(
        "user data moved back from {} to {} (restart required)",
        location.root.display(),
        target.display()
    );
    Ok(())
}

/// Opens the active data folder in the operating system's file manager.
///
/// # Errors
///
/// Returns a human readable message when the folder cannot be created or opened.
pub fn open_data_dir() -> Result<(), String> {
    let location = LOCATION
        .get()
        .ok_or_else(|| "the storage location is not initialised".to_string())?;
    ensure_directory(&location.root)?;
    launch_file_manager(&location.root)
        .map_err(|error| format!("failed to open {}: {error}", location.root.display()))
}

fn resolve(app: &AppHandle) -> Result<StorageLocation, String> {
    let exe_dir = executable_dir()?;
    let default_root = default_root(app)?;
    Ok(resolve_for(&exe_dir, &default_root))
}

/// Pure resolver used by tests: marker next to the exe wins, then a custom
/// pointer in the default config directory, then the default itself.
fn resolve_for(exe_dir: &Path, default_root: &Path) -> StorageLocation {
    let portable_marker = exe_dir.join(PORTABLE_MARKER);
    let portable_default = exe_dir.join(PORTABLE_DATA_FOLDER);
    if portable_marker.is_file() {
        let root =
            marker_root(&portable_marker, exe_dir).unwrap_or_else(|| portable_default.clone());
        if ensure_directory(&root).is_ok() {
            return StorageLocation {
                root,
                default_root: portable_default,
                exe_dir: exe_dir.to_path_buf(),
                mode: StorageMode::Portable,
            };
        }
        log::warn!(
            "portable data folder {} is not writable; falling back to the platform default",
            root.display()
        );
    }

    let pointer = default_root.join(LOCATION_FILE);
    if pointer.is_file() {
        match pointer_root(&pointer) {
            Some(root) if ensure_directory(&root).is_ok() => {
                return StorageLocation {
                    root,
                    default_root: default_root.to_path_buf(),
                    exe_dir: exe_dir.to_path_buf(),
                    mode: StorageMode::Custom,
                };
            }
            Some(root) => log::warn!(
                "custom data folder {} is not writable; falling back to the platform default",
                root.display()
            ),
            None => {}
        }
    }

    if let Err(error) = ensure_directory(default_root) {
        log::warn!(
            "cannot create the default data folder {}: {error}",
            default_root.display()
        );
    }
    StorageLocation {
        root: default_root.to_path_buf(),
        default_root: default_root.to_path_buf(),
        exe_dir: exe_dir.to_path_buf(),
        mode: StorageMode::Default,
    }
}

fn marker_root(marker: &Path, exe_dir: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(marker).ok()?;
    if text.trim().is_empty() {
        return Some(exe_dir.join(PORTABLE_DATA_FOLDER));
    }
    match serde_json::from_str::<PortableMarker>(&text) {
        Ok(parsed) => Some(match parsed.data_dir {
            Some(value) => resolve_relative(&value, exe_dir),
            None => exe_dir.join(PORTABLE_DATA_FOLDER),
        }),
        Err(error) => {
            log::warn!("invalid {}: {error}", marker.display());
            Some(exe_dir.join(PORTABLE_DATA_FOLDER))
        }
    }
}

fn pointer_root(pointer: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(pointer).ok()?;
    match serde_json::from_str::<LocationPointer>(&text) {
        Ok(parsed) => {
            let path = PathBuf::from(parsed.data_dir.trim());
            if path.is_absolute() {
                Some(path)
            } else {
                log::warn!("invalid {}: dataDir must be absolute", pointer.display());
                None
            }
        }
        Err(error) => {
            log::warn!("invalid {}: {error}", pointer.display());
            None
        }
    }
}

fn write_location_pointer(default_root: &Path, target: &Path) -> Result<(), String> {
    ensure_directory(default_root)?;
    store::write_json(
        &default_root.join(LOCATION_FILE),
        &serde_json::json!({ "dataDir": target.to_string_lossy() }),
    )
}

fn remove_location_pointer(default_root: &Path) -> Result<(), String> {
    let pointer = default_root.join(LOCATION_FILE);
    match fs::remove_file(&pointer) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("failed to remove {}: {error}", pointer.display())),
    }
}

fn write_portable_marker(exe_dir: &Path, data_dir: Option<&Path>) -> Result<(), String> {
    let marker = exe_dir.join(PORTABLE_MARKER);
    let value = match data_dir {
        Some(path) => serde_json::json!({ "dataDir": path.to_string_lossy() }),
        None => serde_json::json!({}),
    };
    store::write_json(&marker, &value)
}

fn default_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map_err(|error| format!("failed to resolve the app config directory: {error}"))
}

fn executable_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("failed to resolve the executable path: {error}"))?;
    exe.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("the executable path {} has no parent", exe.display()))
}

fn resolve_relative(value: &str, base: &Path) -> PathBuf {
    let path = PathBuf::from(value.trim());
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

fn normalise_absolute(value: &str) -> Result<PathBuf, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("the data folder path is empty".to_string());
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err("the data folder path must be absolute".to_string());
    }
    Ok(path)
}

fn ensure_directory(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path)
        .map_err(|error| format!("failed to create {}: {error}", path.display()))?;
    Ok(())
}

fn is_nested(parent: &Path, child: &Path) -> bool {
    let parent = normalise_for_compare(parent);
    let child = normalise_for_compare(child);
    child.starts_with(&parent) || parent.starts_with(&child)
}

#[cfg(windows)]
fn normalise_for_compare(path: &Path) -> PathBuf {
    PathBuf::from(path.to_string_lossy().to_lowercase())
}

#[cfg(not(windows))]
fn normalise_for_compare(path: &Path) -> PathBuf {
    path.to_path_buf()
}

fn same_path(left: &Path, right: &Path) -> bool {
    normalise_for_compare(left) == normalise_for_compare(right)
}

fn bool_data_present(directory: &Path) -> bool {
    USER_FILES.iter().any(|name| directory.join(name).is_file())
        || USER_DIRS.iter().any(|name| directory.join(name).is_dir())
}

fn copy_user_data(source: &Path, target: &Path) -> Result<(), String> {
    ensure_directory(target)?;
    for name in USER_FILES {
        let from = source.join(name);
        if !from.is_file() {
            continue;
        }
        let to = target.join(name);
        fs::copy(&from, &to).map_err(|error| {
            format!(
                "failed to copy {} to {}: {error}",
                from.display(),
                to.display()
            )
        })?;
    }
    for name in USER_DIRS {
        let from = source.join(name);
        if from.is_dir() {
            copy_directory(&from, &target.join(name))?;
        }
    }
    Ok(())
}

fn copy_directory(source: &Path, target: &Path) -> Result<(), String> {
    ensure_directory(target)?;
    let entries = fs::read_dir(source)
        .map_err(|error| format!("failed to read {}: {error}", source.display()))?;
    for entry in entries {
        let entry = entry
            .map_err(|error| format!("failed to read an entry of {}: {error}", source.display()))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("failed to inspect {}: {error}", path.display()))?;
        if file_type.is_symlink() {
            log::warn!(
                "skipping symbolic link while moving user data: {}",
                path.display()
            );
            continue;
        }
        let destination = target.join(entry.file_name());
        if file_type.is_dir() {
            copy_directory(&path, &destination)?;
        } else if file_type.is_file() {
            fs::copy(&path, &destination).map_err(|error| {
                format!(
                    "failed to copy {} to {}: {error}",
                    path.display(),
                    destination.display()
                )
            })?;
        }
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn launch_file_manager(directory: &Path) -> io::Result<()> {
    std::process::Command::new("explorer")
        .arg(directory)
        .spawn()
        .map(|_child| ())
}

#[cfg(target_os = "macos")]
fn launch_file_manager(directory: &Path) -> io::Result<()> {
    std::process::Command::new("open")
        .arg(directory)
        .spawn()
        .map(|_child| ())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn launch_file_manager(directory: &Path) -> io::Result<()> {
    std::process::Command::new("xdg-open")
        .arg(directory)
        .spawn()
        .map(|_child| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::TempDir;
    use std::fs;

    #[test]
    fn default_resolution_uses_the_platform_folder() {
        let temp = TempDir::new("storage-default");
        let exe = temp.path().join("exe");
        let default = temp.path().join("config");
        fs::create_dir_all(&exe).expect("exe fixture");
        let location = resolve_for(&exe, &default);
        assert_eq!(location.mode, StorageMode::Default);
        assert_eq!(location.root, default);
        assert_eq!(location.default_root, default);
        assert_eq!(location.exe_dir, exe);
        assert!(default.is_dir());
    }

    #[test]
    fn empty_portable_marker_uses_the_exe_data_folder() {
        let temp = TempDir::new("storage-portable");
        let exe = temp.path().join("exe");
        let default = temp.path().join("config");
        fs::create_dir_all(&exe).expect("exe fixture");
        fs::write(exe.join(PORTABLE_MARKER), b"").expect("marker");
        let location = resolve_for(&exe, &default);
        assert_eq!(location.mode, StorageMode::Portable);
        assert_eq!(location.root, exe.join(PORTABLE_DATA_FOLDER));
        assert_eq!(location.default_root, exe.join(PORTABLE_DATA_FOLDER));
        assert!(location.root.is_dir());
    }

    #[test]
    fn portable_marker_relative_and_absolute_overrides_are_supported() {
        let temp = TempDir::new("storage-portable-path");
        let exe = temp.path().join("exe");
        let default = temp.path().join("config");
        let absolute = temp.path().join("elsewhere");
        fs::create_dir_all(&exe).expect("exe fixture");
        fs::write(
            exe.join(PORTABLE_MARKER),
            serde_json::to_vec(&serde_json::json!({ "dataDir": absolute })).unwrap(),
        )
        .expect("marker");
        let location = resolve_for(&exe, &default);
        assert_eq!(location.mode, StorageMode::Portable);
        assert_eq!(location.root, absolute);

        fs::write(
            exe.join(PORTABLE_MARKER),
            serde_json::to_vec(&serde_json::json!({ "dataDir": "relative-data" })).unwrap(),
        )
        .expect("marker");
        let location = resolve_for(&exe, &default);
        assert_eq!(location.root, exe.join("relative-data"));
    }

    #[test]
    fn custom_pointer_overrides_the_default_folder() {
        let temp = TempDir::new("storage-custom");
        let exe = temp.path().join("exe");
        let default = temp.path().join("config");
        let custom = temp.path().join("custom-data");
        fs::create_dir_all(&exe).expect("exe fixture");
        fs::create_dir_all(&default).expect("config fixture");
        fs::write(
            default.join(LOCATION_FILE),
            serde_json::to_vec(&serde_json::json!({ "dataDir": custom })).unwrap(),
        )
        .expect("pointer");
        let location = resolve_for(&exe, &default);
        assert_eq!(location.mode, StorageMode::Custom);
        assert_eq!(location.root, custom);
        assert_eq!(location.default_root, default);
    }

    #[test]
    fn broken_pointer_and_marker_values_fall_back_safely() {
        let temp = TempDir::new("storage-broken");
        let exe = temp.path().join("exe");
        let default = temp.path().join("config");
        fs::create_dir_all(&exe).expect("exe fixture");
        fs::create_dir_all(&default).expect("config fixture");
        fs::write(default.join(LOCATION_FILE), b"not json").expect("pointer");
        let location = resolve_for(&exe, &default);
        assert_eq!(location.mode, StorageMode::Default);
        assert_eq!(location.root, default);

        fs::write(exe.join(PORTABLE_MARKER), b"not json").expect("marker");
        let location = resolve_for(&exe, &default);
        assert_eq!(location.mode, StorageMode::Portable);
        assert_eq!(location.root, exe.join(PORTABLE_DATA_FOLDER));
    }

    #[test]
    fn copy_user_data_copies_files_and_directories() {
        let temp = TempDir::new("storage-copy");
        let source = temp.path().join("source");
        let target = temp.path().join("target");
        fs::create_dir_all(source.join("plugins/demo")).expect("source plugins");
        fs::create_dir_all(source.join("plugin-data/demo")).expect("source plugin data");
        fs::write(source.join("settings.json"), b"{}").expect("settings");
        fs::write(source.join("sessions.json"), b"[]").expect("sessions");
        fs::write(source.join("plugins/demo/plugin.json"), b"{}").expect("plugin");
        fs::write(source.join("plugin-data/demo/storage.json"), b"{}").expect("storage");

        copy_user_data(&source, &target).expect("copy");
        assert!(target.join("settings.json").is_file());
        assert!(target.join("sessions.json").is_file());
        assert!(target.join("plugins/demo/plugin.json").is_file());
        assert!(target.join("plugin-data/demo/storage.json").is_file());
        assert!(bool_data_present(&target));
    }

    #[test]
    fn same_and_nested_paths_are_detected() {
        let temp = TempDir::new("storage-paths");
        let root = temp.path().join("data");
        fs::create_dir_all(&root).expect("root");
        assert!(same_path(&root, &root));
        assert!(is_nested(&root, &root.join("inside")));
        assert!(is_nested(&root, temp.path()));
        assert!(!is_nested(&root, &temp.path().join("other")));
    }
}
