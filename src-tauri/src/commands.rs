//! Tauri IPC commands.
//!
//! The command surface is exactly the one described in
//! `src/types/contract.ts`; every command returns a `Result` so malformed user
//! input becomes an IPC rejection instead of a panic. Every timer command also
//! publishes `orbit://timer-snapshot` so several windows (and the tray) always
//! observe the same state.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::engine::TimerSnapshot;
use crate::events;
use crate::history::SessionRecord;
use crate::plugin_runtime;
use crate::plugin_storage;
use crate::plugins::{self, PluginEntry};
use crate::settings::{AppSettings, WindowBounds};
use crate::state::AppState;

/// Payload of the [`bootstrap`] command.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapPayload {
    /// Persisted settings.
    pub settings: AppSettings,
    /// Current timer state.
    pub timer: TimerSnapshot,
    /// Recorded sessions, newest first.
    pub sessions: Vec<SessionRecord>,
    /// Application version (`CARGO_PKG_VERSION`).
    pub app_version: String,
    /// `true` when no settings file existed on startup.
    pub first_run: bool,
}

/// Returns everything the shell needs for its first paint.
///
/// # Errors
///
/// This command cannot fail for a healthy app state; the `Result` keeps the IPC
/// surface uniform.
#[tauri::command]
pub fn bootstrap(state: State<'_, AppState>) -> Result<BootstrapPayload, String> {
    Ok(BootstrapPayload {
        settings: state.settings_snapshot(),
        timer: state.snapshot(),
        sessions: state.history_list(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        first_run: state.first_run(),
    })
}

/// Returns the current timer snapshot.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn timer_snapshot(app: AppHandle, state: State<'_, AppState>) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |_, _| Ok(()))
        .map_err(|error| log_error("timer_snapshot", error))
}

/// Starts (or resumes) the timer.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn timer_start(app: AppHandle, state: State<'_, AppState>) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |engine, now| {
            engine.start(now);
            Ok(())
        })
        .map_err(|error| log_error("timer_start", error))
}

/// Pauses a running timer.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn timer_pause(app: AppHandle, state: State<'_, AppState>) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |engine, now| {
            engine.pause(now);
            Ok(())
        })
        .map_err(|error| log_error("timer_pause", error))
}

/// Pauses a running timer, starts it otherwise.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn timer_toggle(app: AppHandle, state: State<'_, AppState>) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |engine, now| {
            engine.toggle(now);
            Ok(())
        })
        .map_err(|error| log_error("timer_toggle", error))
}

/// Reloads the current segment without losing the session focus counter.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn timer_reset(app: AppHandle, state: State<'_, AppState>) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |engine, _| {
            engine.reset();
            Ok(())
        })
        .map_err(|error| log_error("timer_reset", error))
}

/// Loads the next segment of the plan.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn timer_next(app: AppHandle, state: State<'_, AppState>) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |engine, _| {
            engine.next();
            Ok(())
        })
        .map_err(|error| log_error("timer_next", error))
}

/// Loads the previous segment of the plan.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn timer_prev(app: AppHandle, state: State<'_, AppState>) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |engine, _| {
            engine.prev();
            Ok(())
        })
        .map_err(|error| log_error("timer_prev", error))
}

/// Loads the segment at `index` as idle.
///
/// # Errors
///
/// Returns an error when `index` is outside the plan.
#[tauri::command]
pub fn timer_select(
    app: AppHandle,
    index: usize,
    state: State<'_, AppState>,
) -> Result<TimerSnapshot, String> {
    state
        .run_timer_op(&app, |engine, _| engine.select(index))
        .map_err(|error| log_error("timer_select", error))
}

/// Validates, persists and applies new settings.
///
/// The incoming `windowBounds` is ignored (geometry is written through
/// [`save_window_bounds`]); changing the plan emits a fresh timer snapshot
/// because the engine is rebuilt. The executable-plugin runtime is reloaded so
/// newly enabled / trusted plugins start (or stop) receiving events, and the
/// engine change is forwarded as plugin transition hooks.
///
/// # Errors
///
/// Returns an error when the settings cannot be persisted.
#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    let before = state.snapshot();
    let outcome = state
        .update_settings(settings, SystemTime::now())
        .map_err(|error| log_error("update_settings", error))?;
    let after = state.snapshot();
    if outcome.plan_changed {
        events::emit_timer_snapshot(&app, &after);
    }
    plugin_runtime::reload(&app);
    plugin_runtime::observe_transition(&app, &before, &after);
    Ok(outcome.settings)
}

/// Persists the main window geometry.
///
/// # Errors
///
/// Returns an error when the geometry is invalid or cannot be persisted.
#[tauri::command]
pub fn save_window_bounds(bounds: WindowBounds, state: State<'_, AppState>) -> Result<(), String> {
    state
        .save_window_bounds(bounds)
        .map_err(|error| log_error("save_window_bounds", error))
}

/// Returns the recorded sessions, newest first.
///
/// # Errors
///
/// This command cannot fail for a healthy app state.
#[tauri::command]
pub fn history_list(state: State<'_, AppState>) -> Result<Vec<SessionRecord>, String> {
    Ok(state.history_list())
}

/// Deletes every recorded session.
///
/// # Errors
///
/// Returns an error when the history file cannot be written.
#[tauri::command]
pub fn history_clear(state: State<'_, AppState>) -> Result<(), String> {
    state
        .history_clear()
        .map_err(|error| log_error("history_clear", error))
}

/// Exports the recorded sessions as RFC 4180 CSV and returns the row count.
///
/// # Errors
///
/// Returns an error when the target path is invalid or cannot be written.
#[tauri::command]
pub fn export_sessions_csv(path: String, state: State<'_, AppState>) -> Result<usize, String> {
    state
        .export_sessions_csv(&path)
        .map_err(|error| log_error("export_sessions_csv", error))
}

/// Lists the plugins installed in `<app_config_dir>/plugins`, sorted by id.
///
/// Invalid manifests are skipped with a warning instead of failing the command;
/// see [`crate::plugins`] for the manifest format and validation rules. The
/// executable-plugin runtime is reloaded so a plugin installed (or fixed) while
/// the shell was open becomes runnable without restarting Orbit.
///
/// # Errors
///
/// Returns an error when the plugin directory cannot be resolved, created or
/// read.
#[tauri::command]
pub fn plugins_list(app: AppHandle) -> Result<Vec<PluginEntry>, String> {
    let installed =
        plugins::list_installed(&app).map_err(|error| log_error("plugins_list", error))?;
    plugin_runtime::reload(&app);
    Ok(installed)
}

/// Returns the UTF-8 source of a JavaScript plugin entry.
///
/// `id` must name an installed plugin whose manifest declares
/// `"code": { "runtime": "javascript", ... }`; declarative plugins and
/// executable (non-JavaScript) plugins are rejected with a clear error. The
/// source is at most 256 KiB and is read from the declared entry file inside the
/// plugin folder.
///
/// # Errors
///
/// Returns an error when the plugin is not installed, has no JavaScript code or
/// its entry cannot be read safely.
#[tauri::command]
pub fn plugin_code(app: AppHandle, id: String) -> Result<String, String> {
    plugins::read_javascript_source(&app, &id).map_err(|error| log_error("plugin_code", error))
}

/// Reads one value from a plugin's private storage.
///
/// # Errors
///
/// Returns an error when the plugin id or key is invalid or the storage file
/// cannot be read.
#[tauri::command]
pub fn plugin_storage_get(
    app: AppHandle,
    id: String,
    key: String,
) -> Result<Option<String>, String> {
    plugin_storage::get(&app, &id, &key).map_err(|error| log_error("plugin_storage_get", error))
}

/// Stores one value in a plugin's private storage.
///
/// # Errors
///
/// Returns an error when the plugin id / key / value is invalid or the storage
/// document would exceed its size limit.
#[tauri::command]
pub fn plugin_storage_set(
    app: AppHandle,
    id: String,
    key: String,
    value: String,
) -> Result<(), String> {
    plugin_storage::set(&app, &id, &key, &value)
        .map_err(|error| log_error("plugin_storage_set", error))
}

/// Deletes one value from a plugin's private storage.
///
/// # Errors
///
/// Returns an error when the plugin id or key is invalid or the storage file
/// cannot be written.
#[tauri::command]
pub fn plugin_storage_delete(app: AppHandle, id: String, key: String) -> Result<(), String> {
    plugin_storage::delete(&app, &id, &key)
        .map_err(|error| log_error("plugin_storage_delete", error))
}

/// Lists every key in a plugin's private storage, sorted.
///
/// # Errors
///
/// Returns an error when the plugin id is invalid or the storage file cannot be
/// read.
#[tauri::command]
pub fn plugin_storage_list(app: AppHandle, id: String) -> Result<Vec<String>, String> {
    plugin_storage::list(&app, &id).map_err(|error| log_error("plugin_storage_list", error))
}

/// Deletes every value in a plugin's private storage.
///
/// # Errors
///
/// Returns an error when the plugin id is invalid or the storage file cannot be
/// written.
#[tauri::command]
pub fn plugin_storage_clear(app: AppHandle, id: String) -> Result<(), String> {
    plugin_storage::clear(&app, &id).map_err(|error| log_error("plugin_storage_clear", error))
}

/// Opens the plugin folder in the operating system's file manager.
///
/// The folder is created first when it does not exist. The file manager is
/// spawned without being waited on, and the shell receives `null`.
///
/// # Errors
///
/// Returns an error when the plugin folder cannot be created or the file
/// manager cannot be spawned.
#[tauri::command]
pub fn open_plugins_dir(app: AppHandle) -> Result<(), String> {
    plugins::open_plugins_dir(&app).map_err(|error| log_error("open_plugins_dir", error))
}

/// Current user-data folder, its mode and the default/portable fallback.
#[tauri::command]
pub fn storage_info() -> Result<crate::storage_location::StorageInfo, String> {
    crate::storage_location::info().map_err(|error| log_error("storage_info", error))
}

/// Copies user data to a new absolute folder and points future launches at it.
///
/// The shell restarts the app after this succeeds.
#[tauri::command]
pub fn set_data_dir(path: String) -> Result<(), String> {
    crate::storage_location::change_data_dir(&path)
        .map_err(|error| log_error("set_data_dir", error))
}

/// Moves user data back to the default or portable folder and clears the override.
#[tauri::command]
pub fn reset_data_dir() -> Result<(), String> {
    crate::storage_location::reset_data_dir().map_err(|error| log_error("reset_data_dir", error))
}

/// Opens the active user-data folder in the file manager.
#[tauri::command]
pub fn open_data_dir() -> Result<(), String> {
    crate::storage_location::open_data_dir().map_err(|error| log_error("open_data_dir", error))
}

/// Confetti presets accepted from the plugin bridge.
const CELEBRATION_PRESETS: [&str; 15] = [
    "random",
    "classic-burst",
    "confetti-rain",
    "fireworks",
    "rainbow-celebration",
    "gold-coins",
    "matrix-rain",
    "space-wormhole",
    "dragon-breath",
    "quantum-explosion",
    "galaxy-spiral",
    "candy-shower",
    "lightning-storm",
    "aurora-dance",
    "pixel-explosion",
];
/// How long the transparent celebration window stays visible.
const CELEBRATION_DURATION: Duration = Duration::from_millis(6500);
/// Latest celebration generation; older hide timers must not hide a newer one.
static CELEBRATION_GENERATION: AtomicU64 = AtomicU64::new(0);

/// Shows the transparent, click-through celebration overlay over the current
/// monitor without changing the main window's size or fullscreen state.
#[tauri::command]
pub fn show_celebration(app: AppHandle, preset: String) -> Result<(), String> {
    if !CELEBRATION_PRESETS.contains(&preset.as_str()) {
        return Err(format!("unknown celebration preset {preset:?}"));
    }
    let overlay = app
        .get_webview_window("celebration")
        .ok_or_else(|| "the celebration window is not available".to_string())?;
    let main = app.get_webview_window("main");
    if let Some(main) = main.as_ref()
        && let Ok(Some(monitor)) = main.current_monitor()
    {
        overlay
            .set_position(*monitor.position())
            .map_err(|error| format!("could not position the celebration window: {error}"))?;
        overlay
            .set_size(*monitor.size())
            .map_err(|error| format!("could not size the celebration window: {error}"))?;
    }
    overlay
        .set_ignore_cursor_events(true)
        .map_err(|error| format!("could not make the celebration window click-through: {error}"))?;
    overlay
        .show()
        .map_err(|error| format!("could not show the celebration window: {error}"))?;
    app.emit_to("celebration", events::EVENT_CELEBRATION, preset)
        .map_err(|error| format!("could not start the celebration: {error}"))?;
    if let Some(main) = main
        && main.is_visible().unwrap_or(false)
    {
        let _ = main.set_focus();
    }

    let generation = CELEBRATION_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app_handle = app;
    std::thread::spawn(move || {
        std::thread::sleep(CELEBRATION_DURATION);
        if CELEBRATION_GENERATION.load(Ordering::SeqCst) == generation
            && let Some(overlay) = app_handle.get_webview_window("celebration")
        {
            let _ = overlay.hide();
        }
    });
    Ok(())
}

/// Relaunches the app so a changed data folder takes effect.
#[tauri::command]
pub fn restart_app(app: AppHandle) {
    log::info!("restarting Orbit to apply the data folder change");
    app.restart();
}

fn log_error(action: &str, error: String) -> String {
    log::warn!("command {action} failed: {error}");
    error
}
