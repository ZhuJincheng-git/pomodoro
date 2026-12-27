//! Orbit — a focused, low-footprint Pomodoro timer.
//!
//! The library crate contains the whole Rust core: the pure timer engine
//! ([`engine`]), the persisted settings ([`settings`]) and session history
//! ([`history`]), the system tray ([`tray`]), native notifications
//! ([`notify`]), the shared runtime state ([`state`]) and the IPC surface
//! ([`commands`] / [`events`]).
//!
//! The Tauri binary is a thin wrapper around [`run`]. Behaviour is specified by
//! `docs/ARCHITECTURE.md` and the wire types mirror `src/types/contract.ts`.

pub mod commands;
pub mod engine;
pub mod events;
pub mod history;
pub mod notification_identity;
pub mod notify;
pub mod plugin_runtime;
pub mod plugin_storage;
pub mod plugins;
pub mod settings;
pub mod state;
pub mod storage_location;
pub mod store;
pub mod tray;
pub mod window_morph;

use std::time::{Duration, SystemTime};

use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalRect, PhysicalSize, RunEvent, Window, WindowEvent,
};

use crate::settings::{AppSettings, WindowBounds};
use crate::state::AppState;

/// Cadence of the background tick thread.
const TICK_INTERVAL: Duration = Duration::from_millis(200);

/// How long the window may stay invisible before Rust shows it as a fallback.
///
/// The shell normally shows the window after its first paint; this timer only
/// exists so a frontend failure can never leave the app alive but invisible.
const WINDOW_SHOW_FALLBACK: Duration = Duration::from_millis(2500);

/// Poll cadence of the window-show fallback thread.
const WINDOW_SHOW_POLL: Duration = Duration::from_millis(100);

/// Runs the Orbit application.
///
/// This creates the Tauri app, registers the plugins (single instance first so a
/// second launch is detected before any other setup runs), installs the state,
/// the tray icon and the window lifecycle handlers, and then enters the event
/// loop.
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            log::info!("a second Orbit instance was started; focusing the main window");
            tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_dialog::init())
        .setup(setup)
        .on_window_event(on_window_event)
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::timer_snapshot,
            commands::timer_start,
            commands::timer_pause,
            commands::timer_toggle,
            commands::timer_reset,
            commands::timer_next,
            commands::timer_prev,
            commands::timer_select,
            commands::update_settings,
            commands::save_window_bounds,
            commands::history_list,
            commands::history_clear,
            commands::export_sessions_csv,
            commands::plugins_list,
            commands::open_plugins_dir,
            commands::plugin_code,
            commands::plugin_storage_get,
            commands::plugin_storage_set,
            commands::plugin_storage_delete,
            commands::plugin_storage_list,
            commands::plugin_storage_clear,
            commands::storage_info,
            commands::set_data_dir,
            commands::reset_data_dir,
            commands::open_data_dir,
            commands::restart_app,
            commands::show_celebration,
            window_morph::morph_window,
            window_morph::cancel_window_morph,
        ])
        .build(tauri::generate_context!());

    match result {
        Ok(app) => app.run(|app_handle, event| match event {
            RunEvent::ExitRequested { .. } => {
                if let Some(state) = app_handle.try_state::<AppState>() {
                    state.mark_quitting();
                }
                shutdown_plugin_runtime(app_handle);
            }
            RunEvent::Exit => shutdown_plugin_runtime(app_handle),
            _ => {}
        }),
        Err(error) => log::error!("failed to create the Orbit application: {error}"),
    }
}

/// Stops the executable-plugin heartbeat thread; called on the shutdown events.
fn shutdown_plugin_runtime(app: &AppHandle) {
    if let Some(runtime) = app.try_state::<plugin_runtime::PluginRuntime>() {
        runtime.shutdown();
    }
}

/// Tauri setup hook: builds the state, tray, window configuration and threads.
fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    if let Err(error) = setup_inner(app) {
        log::error!("failed to initialise Orbit: {error}");
        return Err(std::io::Error::other(error).into());
    }
    Ok(())
}

fn setup_inner(app: &mut tauri::App) -> Result<(), String> {
    let handle = app.handle().clone();
    // Resolve the portable/custom user-data folder before any store or log file
    // is opened. The log plugin is installed here (not in the builder) so its
    // file lives inside the same movable data folder.
    storage_location::init(&handle)?;
    let log_dir = storage_location::data_root(&handle)?.join("logs");
    let log_plugin = tauri_plugin_log::Builder::new()
        .clear_targets()
        .target(tauri_plugin_log::Target::new(
            tauri_plugin_log::TargetKind::Folder {
                path: log_dir,
                file_name: Some("Orbit".to_string()),
            },
        ))
        .level(log::LevelFilter::Info)
        .build();
    if let Err(error) = handle.plugin(log_plugin) {
        eprintln!("failed to initialise the log plugin: {error}");
    }
    if let Ok(info) = storage_location::info() {
        log::info!("user data folder: {} ({:?})", info.data_dir, info.mode);
    }
    // Tauri's automatic window creation runs before this hook. The main and
    // celebration windows are marked `create: false` so state is managed first;
    // a fast webview can then never race a not-yet-managed state on a slow
    // login. The frontend also retries transient bootstrap failures.
    let state = AppState::load(&handle)?;
    let settings = state.settings_snapshot();
    let snapshot = state.snapshot();
    if !app.manage(state) {
        return Err("the application state was already managed".to_string());
    }
    create_configured_windows(app)?;
    restore_main_window(&handle, &settings)?;

    // Non-critical identity setup and tray creation happen after state and
    // windows exist, so their COM/shell work cannot block the first IPC.
    notification_identity::prepare(&handle);
    let tray_handles = tray::create(&handle, &settings, &snapshot)?;
    handle.state::<AppState>().install_tray(tray_handles);

    install_plugin_runtime(&handle);
    spawn_tick_thread(handle.clone());
    spawn_window_show_fallback(handle);

    log::info!("Orbit {} started", env!("CARGO_PKG_VERSION"));
    Ok(())
}

/// Creates the windows that were deferred from Tauri's automatic setup.
///
/// Creating them after `AppState` is managed guarantees that an early
/// `bootstrap` command can never fail with "state not managed".
fn create_configured_windows(app: &mut tauri::App) -> Result<(), String> {
    let configs = app.config().app.windows.clone();
    for config in configs.iter().filter(|window| !window.create) {
        tauri::WebviewWindowBuilder::from_config(app.handle(), config)
            .map_err(|error| format!("failed to prepare window {:?}: {error}", config.label))?
            .build()
            .map_err(|error| format!("failed to create window {:?}: {error}", config.label))?;
    }
    Ok(())
}

/// Creates, installs and reloads the executable-plugin runtime.
///
/// A failure to initialise the runtime only disables executable plugins; the
/// app keeps working. After the runtime is managed it is reloaded from the
/// current settings and manifests, the heartbeat thread is started and the
/// one-shot `app.started` hook is dispatched.
fn install_plugin_runtime(app: &AppHandle) {
    let runtime = match plugin_runtime::PluginRuntime::new(app) {
        Ok(runtime) => runtime,
        Err(error) => {
            log::error!("failed to initialise the plugin runtime: {error}");
            return;
        }
    };
    if !app.manage(runtime) {
        log::warn!("the plugin runtime was already managed; not installing it twice");
        return;
    }
    plugin_runtime::reload(app);
    plugin_runtime::spawn_heartbeat_thread(app);
    plugin_runtime::dispatch_app_started(app);
}

/// Restores the remembered window geometry.
///
/// A saved rectangle is only reused when it actually intersects a monitor; the
/// clamped rectangle is kept inside that monitor's work area. When the saved
/// rectangle is off screen the window is centred instead.
fn restore_main_window(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "the main window was not created".to_string())?;

    if let Some(bounds) = settings.window_bounds {
        match clamp_to_monitors(app, bounds) {
            Some(bounds) => {
                window
                    .set_size(PhysicalSize::new(bounds.width, bounds.height))
                    .map_err(|error| format!("failed to restore the window size: {error}"))?;
                window
                    .set_position(PhysicalPosition::new(bounds.x, bounds.y))
                    .map_err(|error| format!("failed to restore the window position: {error}"))?;
            }
            None => {
                log::info!("the remembered window rectangle is off screen; centring the window");
                window
                    .center()
                    .map_err(|error| format!("failed to centre the window: {error}"))?;
            }
        }
    }

    Ok(())
}

/// Finds the monitor with the largest overlap and clamps the rectangle into its
/// work area. Returns `None` when the rectangle does not intersect any monitor.
fn clamp_to_monitors(app: &AppHandle, bounds: WindowBounds) -> Option<WindowBounds> {
    let monitors = app.available_monitors().ok()?;
    let mut best: Option<WindowBounds> = None;
    let mut best_overlap = 0_u64;

    for monitor in &monitors {
        let work_area = monitor.work_area();
        let overlap = intersection_area(bounds, work_area);
        if overlap > best_overlap {
            best_overlap = overlap;
            best = Some(clamp_to_work_area(bounds, work_area));
        }
    }

    best
}

fn intersection_area(bounds: WindowBounds, work_area: &PhysicalRect<i32, u32>) -> u64 {
    let left = i64::from(bounds.x).max(i64::from(work_area.position.x));
    let top = i64::from(bounds.y).max(i64::from(work_area.position.y));
    let right = (i64::from(bounds.x) + i64::from(bounds.width))
        .min(i64::from(work_area.position.x) + i64::from(work_area.size.width));
    let bottom = (i64::from(bounds.y) + i64::from(bounds.height))
        .min(i64::from(work_area.position.y) + i64::from(work_area.size.height));
    if right <= left || bottom <= top {
        0
    } else {
        (right - left) as u64 * (bottom - top) as u64
    }
}

fn clamp_to_work_area(bounds: WindowBounds, work_area: &PhysicalRect<i32, u32>) -> WindowBounds {
    let width = bounds.width.min(work_area.size.width.max(1));
    let height = bounds.height.min(work_area.size.height.max(1));
    let min_x = i64::from(work_area.position.x);
    let min_y = i64::from(work_area.position.y);
    let max_x = min_x + i64::from(work_area.size.width) - i64::from(width);
    let max_y = min_y + i64::from(work_area.size.height) - i64::from(height);

    WindowBounds {
        x: i64::from(bounds.x).clamp(min_x, max_x) as i32,
        y: i64::from(bounds.y).clamp(min_y, max_y) as i32,
        width,
        height,
    }
}

/// Window lifecycle: close-to-tray and a deterministic quit path.
///
/// The owner asked for "clicking close hides to tray", so a close request always
/// hides the window while the app keeps running; only an explicit Quit (which
/// marks the app as quitting) is allowed to close it.
fn on_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        let app = window.app_handle();
        let Some(state) = app.try_state::<AppState>() else {
            return;
        };
        if state.is_quitting() {
            return;
        }
        api.prevent_close();
        if let Err(error) = window.hide() {
            log::warn!("failed to hide the window instead of closing it: {error}");
        }
        log::info!("window close intercepted; hiding to the tray");
    }
}

/// Starts the single background thread that advances the engine.
fn spawn_tick_thread(app: AppHandle) {
    let spawned = std::thread::Builder::new()
        .name("orbit-tick".to_string())
        .spawn(move || tick_loop(app));
    if let Err(error) = spawned {
        log::error!("failed to start the timer thread: {error}");
    }
}

fn tick_loop(app: AppHandle) {
    log::info!("timer thread started ({TICK_INTERVAL:?} cadence)");
    loop {
        std::thread::sleep(TICK_INTERVAL);
        let Some(state) = app.try_state::<AppState>() else {
            log::error!("the application state disappeared; stopping the timer thread");
            break;
        };
        if state.is_quitting() {
            break;
        }

        let settings = state.settings_snapshot();
        let update = state.advance(SystemTime::now());
        events::publish_update(&app, &settings, &update);
        plugin_runtime::observe_transition(&app, &update.before, &update.snapshot);
        state.sync_tray(&update.snapshot, &settings, update.auto_advancing);
    }
    log::info!("timer thread stopped");
}

/// Shows the window if the frontend never did (for example after a webview
/// crash) so the app can never end up running invisibly.
///
/// The thread stops watching as soon as the window became visible once, so
/// hiding it to the tray during the first seconds is not undone.
fn spawn_window_show_fallback(app: AppHandle) {
    let spawned = std::thread::Builder::new()
        .name("orbit-window-show".to_string())
        .spawn(move || {
            let deadline = std::time::Instant::now() + WINDOW_SHOW_FALLBACK;
            while std::time::Instant::now() < deadline {
                std::thread::sleep(WINDOW_SHOW_POLL);
                let Some(window) = app.get_webview_window("main") else {
                    return;
                };
                match window.is_visible() {
                    Ok(true) => return,
                    Ok(false) => {}
                    Err(error) => log::warn!("failed to check the window visibility: {error}"),
                }
            }

            let Some(window) = app.get_webview_window("main") else {
                return;
            };
            log::warn!(
                "the shell did not show the window within {WINDOW_SHOW_FALLBACK:?}; showing it from Rust"
            );
            if let Err(error) = window.show() {
                log::warn!("fallback show failed: {error}");
            }
            if let Err(error) = window.set_focus() {
                log::warn!("fallback focus failed: {error}");
            }
        });
    if let Err(error) = spawned {
        log::error!("failed to start the window-show fallback thread: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::{clamp_to_work_area, intersection_area};
    use crate::settings::WindowBounds;
    use tauri::PhysicalRect;

    fn work_area() -> PhysicalRect<i32, u32> {
        PhysicalRect {
            position: tauri::PhysicalPosition::new(0, 0),
            size: tauri::PhysicalSize::new(1920, 1040),
        }
    }

    #[test]
    fn bounds_inside_the_work_area_are_kept() {
        let bounds = WindowBounds {
            x: 100,
            y: 80,
            width: 860,
            height: 680,
        };
        assert_eq!(clamp_to_work_area(bounds, &work_area()), bounds);
    }

    #[test]
    fn bounds_are_clamped_into_the_work_area() {
        let bounds = WindowBounds {
            x: -200,
            y: 900,
            width: 860,
            height: 680,
        };
        let clamped = clamp_to_work_area(bounds, &work_area());
        assert_eq!(clamped.x, 0);
        assert_eq!(clamped.y, 1040 - 680);
        assert_eq!(clamped.width, 860);
        assert_eq!(clamped.height, 680);
    }

    #[test]
    fn oversized_bounds_are_shrunk_to_the_work_area() {
        let bounds = WindowBounds {
            x: 0,
            y: 0,
            width: 4000,
            height: 3000,
        };
        let clamped = clamp_to_work_area(bounds, &work_area());
        assert_eq!(clamped.width, 1920);
        assert_eq!(clamped.height, 1040);
        assert_eq!(clamped.x, 0);
        assert_eq!(clamped.y, 0);
    }

    #[test]
    fn intersection_is_computed_in_area() {
        let area = work_area();
        let inside = WindowBounds {
            x: 100,
            y: 100,
            width: 200,
            height: 200,
        };
        assert_eq!(intersection_area(inside, &area), 40_000);

        let off_screen = WindowBounds {
            x: 5000,
            y: 5000,
            width: 200,
            height: 200,
        };
        assert_eq!(intersection_area(off_screen, &area), 0);

        let partial = WindowBounds {
            x: -100,
            y: -100,
            width: 200,
            height: 200,
        };
        assert_eq!(intersection_area(partial, &area), 10_000);
    }
}
