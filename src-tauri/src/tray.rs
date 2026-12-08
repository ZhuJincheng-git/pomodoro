//! System tray icon, its menu and the tray-driven actions.
//!
//! The tray is created from Rust (the `app.trayIcon` config in
//! `tauri.conf.json` is intentionally unused) so that it keeps working while the
//! window is hidden. The menu mirrors the actions described in
//! `docs/ARCHITECTURE.md` §5; the Start/Pause label and the tooltip clock are
//! kept in sync from the tick thread, which is the only writer of
//! [`TrayHandles`].

use std::sync::Mutex;
use std::sync::PoisonError;
use std::time::SystemTime;

use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::engine::{SegmentKind, TimerEngine, TimerSnapshot, TimerStatus};
use crate::events::{self, UiCommand};
use crate::settings::{AppSettings, LanguageId};
use crate::state::AppState;

/// Identifier of the tray icon.
pub const TRAY_ID: &str = "orbit-tray";

const ID_SHOW_HIDE: &str = "orbit-tray-show-hide";
const ID_START_PAUSE: &str = "orbit-tray-start-pause";
const ID_NEXT: &str = "orbit-tray-next";
const ID_RESET: &str = "orbit-tray-reset";
const ID_MINI: &str = "orbit-tray-mini";
const ID_QUIT: &str = "orbit-tray-quit";

/// Menu items that must stay reachable for dynamic updates.
pub struct TrayHandles {
    tray: TrayIcon,
    show_hide: MenuItem<Wry>,
    start_pause: MenuItem<Wry>,
    next: MenuItem<Wry>,
    reset: MenuItem<Wry>,
    mini: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    cache: Mutex<TrayCache>,
}

#[derive(Debug)]
struct TrayCache {
    language: LanguageId,
    tooltip: String,
    start_pause_label: String,
}

impl TrayHandles {
    /// Updates the tooltip and the dynamic labels.
    ///
    /// Every setter is guarded by a cached value so the 200 ms tick thread only
    /// calls into the OS when something actually changed.
    pub fn sync(&self, snapshot: &TimerSnapshot, settings: &AppSettings, auto_advancing: bool) {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);

        if cache.language != settings.language {
            cache.language = settings.language;
            apply_language(self, settings.language);
            cache.start_pause_label.clear();
            cache.tooltip.clear();
        }

        let start_pause_label = start_pause_label(snapshot, settings.language);
        if cache.start_pause_label != start_pause_label {
            if let Err(error) = self.start_pause.set_text(&start_pause_label) {
                log::warn!("failed to update the tray Start/Pause label: {error}");
            } else {
                cache.start_pause_label = start_pause_label;
            }
        }

        let tooltip = tooltip_text(snapshot, settings.language, auto_advancing);
        if cache.tooltip != tooltip {
            if let Err(error) = self.tray.set_tooltip(Some(tooltip.as_str())) {
                log::warn!("failed to update the tray tooltip: {error}");
            } else {
                cache.tooltip = tooltip;
            }
        }
    }
}

/// Creates the tray icon and its menu.
///
/// # Errors
///
/// Returns a human readable message when a menu item or the icon cannot be
/// created.
pub fn create(
    app: &AppHandle,
    settings: &AppSettings,
    snapshot: &TimerSnapshot,
) -> Result<TrayHandles, String> {
    let language = settings.language;
    let tooltip = tooltip_text(snapshot, language, false);
    let start_label = start_pause_label(snapshot, language);

    let menu_error = |error: tauri::Error| format!("failed to build the tray menu: {error}");

    let show_hide = MenuItem::with_id(
        app,
        ID_SHOW_HIDE,
        label(language, "显示/隐藏窗口", "Show / Hide"),
        true,
        None::<&str>,
    )
    .map_err(menu_error)?;
    let start_pause = MenuItem::with_id(app, ID_START_PAUSE, &start_label, true, None::<&str>)
        .map_err(menu_error)?;
    let next = MenuItem::with_id(
        app,
        ID_NEXT,
        label(language, "下一时段", "Next segment"),
        true,
        None::<&str>,
    )
    .map_err(menu_error)?;
    let reset = MenuItem::with_id(
        app,
        ID_RESET,
        label(language, "重置", "Reset"),
        true,
        None::<&str>,
    )
    .map_err(menu_error)?;
    let mini = MenuItem::with_id(
        app,
        ID_MINI,
        label(language, "迷你视图", "Mini view"),
        true,
        None::<&str>,
    )
    .map_err(menu_error)?;
    let quit = MenuItem::with_id(
        app,
        ID_QUIT,
        label(language, "退出", "Quit"),
        true,
        None::<&str>,
    )
    .map_err(menu_error)?;

    let first_separator = PredefinedMenuItem::separator(app).map_err(menu_error)?;
    let second_separator = PredefinedMenuItem::separator(app).map_err(menu_error)?;

    let menu = Menu::with_items(
        app,
        &[
            &show_hide,
            &first_separator,
            &start_pause,
            &next,
            &reset,
            &second_separator,
            &mini,
            &quit,
        ],
    )
    .map_err(menu_error)?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip(tooltip.clone())
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_tray_icon_event);
    match app.default_window_icon().cloned() {
        Some(icon) => builder = builder.icon(icon),
        None => log::warn!("no window icon is available for the tray icon"),
    }

    let tray = builder
        .build(app)
        .map_err(|error| format!("failed to create the tray icon: {error}"))?;

    Ok(TrayHandles {
        tray,
        show_hide,
        start_pause,
        next,
        reset,
        mini,
        quit,
        cache: Mutex::new(TrayCache {
            language,
            tooltip,
            start_pause_label: start_label,
        }),
    })
}

/// Shows, unminimises and focuses the main window, then tells the shell to
/// re-enter its normal presentation.
pub fn show_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        log::warn!("the main window is missing; cannot show it");
        return;
    };
    if let Err(error) = window.unminimize() {
        log::warn!("failed to unminimise the main window: {error}");
    }
    if let Err(error) = window.show() {
        log::warn!("failed to show the main window: {error}");
    }
    if let Err(error) = window.set_focus() {
        log::warn!("failed to focus the main window: {error}");
    }
    events::emit_ui_command(app, UiCommand::ShowWindow);
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    handle_menu_event(app, event.id().as_ref());
}

fn on_tray_icon_event(tray: &TrayIcon, event: TrayIconEvent) {
    match event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        }
        | TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        } => show_main_window(tray.app_handle()),
        _ => {}
    }
}

fn handle_menu_event(app: &AppHandle, id: &str) {
    match id {
        ID_SHOW_HIDE => toggle_window_visibility(app),
        ID_START_PAUSE => run_engine_op(app, "start/pause", |engine, now| {
            engine.toggle(now);
            Ok(())
        }),
        ID_NEXT => run_engine_op(app, "next", |engine, _| {
            engine.next();
            Ok(())
        }),
        ID_RESET => run_engine_op(app, "reset", |engine, _| {
            engine.reset();
            Ok(())
        }),
        ID_MINI => events::emit_ui_command(app, UiCommand::ToggleMini),
        ID_QUIT => quit(app),
        other => log::warn!("unhandled tray menu event {other:?}"),
    }
}

fn run_engine_op<F>(app: &AppHandle, action: &str, operation: F)
where
    F: FnOnce(&mut TimerEngine, SystemTime) -> Result<(), String>,
{
    let state = app.state::<AppState>();
    if let Err(error) = state.run_timer_op(app, operation) {
        log::warn!("tray action {action} failed: {error}");
    }
}

fn toggle_window_visibility(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        log::warn!("the main window is missing; cannot toggle it");
        return;
    };
    match window.is_visible() {
        Ok(true) => {
            if let Err(error) = window.hide() {
                log::warn!("failed to hide the main window: {error}");
            }
        }
        Ok(false) => show_main_window(app),
        Err(error) => {
            log::warn!("failed to query main window visibility: {error}");
            show_main_window(app);
        }
    }
}

fn quit(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.mark_quitting();
    log::info!("quitting Orbit from the tray menu");
    app.exit(0);
}

/// Localised timer phase name.
fn kind_label(kind: SegmentKind, language: LanguageId) -> &'static str {
    let zh = language == LanguageId::Zh;
    match kind {
        SegmentKind::Focus => {
            if zh {
                "专注"
            } else {
                "Focus"
            }
        }
        SegmentKind::ShortBreak => {
            if zh {
                "短休"
            } else {
                "Break"
            }
        }
        SegmentKind::LongBreak => {
            if zh {
                "长休"
            } else {
                "Long Break"
            }
        }
    }
}

fn label(language: LanguageId, zh: &'static str, en: &'static str) -> &'static str {
    if language == LanguageId::Zh { zh } else { en }
}

fn start_pause_label(snapshot: &TimerSnapshot, language: LanguageId) -> String {
    if snapshot.status == TimerStatus::Running {
        label(language, "暂停", "Pause").to_string()
    } else {
        label(language, "开始", "Start").to_string()
    }
}

fn tooltip_text(snapshot: &TimerSnapshot, language: LanguageId, auto_advancing: bool) -> String {
    match snapshot.status {
        TimerStatus::Idle => format!("Orbit · {}", label(language, "就绪", "Ready")),
        TimerStatus::Running => format!(
            "Orbit · {} {}",
            kind_label(current_kind(snapshot), language),
            clock(snapshot.remaining_ms)
        ),
        TimerStatus::Paused => format!("Orbit · {}", label(language, "已暂停", "Paused")),
        TimerStatus::SegmentComplete => {
            if auto_advancing {
                format!(
                    "Orbit · {}",
                    label(language, "自动继续中", "Auto-advancing")
                )
            } else {
                format!(
                    "Orbit · {}",
                    label(language, "时段完成", "Segment complete")
                )
            }
        }
        TimerStatus::SessionComplete => {
            format!(
                "Orbit · {}",
                label(language, "本次完成", "Session complete")
            )
        }
    }
}

fn current_kind(snapshot: &TimerSnapshot) -> SegmentKind {
    snapshot
        .schedule
        .get(snapshot.index)
        .map_or(SegmentKind::Focus, |segment| segment.kind)
}

fn clock(remaining_ms: u64) -> String {
    let total_seconds = remaining_ms.div_ceil(1000);
    format!("{:02}:{:02}", total_seconds / 60, total_seconds % 60)
}

fn apply_language(handles: &TrayHandles, language: LanguageId) {
    let items = [
        (
            &handles.show_hide,
            label(language, "显示/隐藏窗口", "Show / Hide"),
        ),
        (&handles.next, label(language, "下一时段", "Next segment")),
        (&handles.reset, label(language, "重置", "Reset")),
        (&handles.mini, label(language, "迷你视图", "Mini view")),
        (&handles.quit, label(language, "退出", "Quit")),
    ];
    for (item, text) in items {
        if let Err(error) = item.set_text(text) {
            log::warn!("failed to localise a tray menu item: {error}");
        }
    }
}
