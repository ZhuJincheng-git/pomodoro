//! IPC events emitted from the Rust core to the React shell.
//!
//! Event names and payload shapes mirror `src/types/contract.ts` and
//! `docs/ARCHITECTURE.md` §5 exactly.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::engine::{SegmentKind, TimerSnapshot};
use crate::notify;
use crate::settings::AppSettings;
use crate::state::TimerUpdate;

/// Snapshot event: emitted on every engine state transition.
pub const EVENT_TIMER_SNAPSHOT: &str = "orbit://timer-snapshot";
/// High frequency tick event, emitted every 200 ms while the timer counts down.
pub const EVENT_TIMER_TICK: &str = "orbit://timer-tick";
/// Emitted once when a segment reaches zero.
pub const EVENT_SEGMENT_COMPLETED: &str = "orbit://segment-completed";
/// Emitted when settings were changed from Rust (the tray menu).
pub const EVENT_SETTINGS_CHANGED: &str = "orbit://settings-changed";
/// Emitted when the tray asks the shell to perform a UI action.
pub const EVENT_UI_COMMAND: &str = "orbit://ui-command";
/// Emitted for every event a JavaScript plugin subscribed to; the shell's
/// plugin worker host forwards it to the sandboxed worker.
pub const EVENT_PLUGIN_EVENT: &str = "orbit://plugin-event";
/// Emitted to the transparent celebration window when a confetti preset starts.
pub const EVENT_CELEBRATION: &str = "orbit://celebration";

/// Payload of [`EVENT_TIMER_TICK`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TickPayload {
    /// Remaining milliseconds of the current segment.
    pub remaining_ms: u64,
    /// Progress of the current segment, `0.0..=1.0`.
    pub progress: f64,
    /// `true` while the engine is auto-advancing after a completed segment.
    pub auto_advancing: bool,
}

/// Payload of [`EVENT_SEGMENT_COMPLETED`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentCompletedPayload {
    /// Kind of the segment that just finished.
    pub completed_kind: SegmentKind,
    /// Kind of the next segment, or `null` after the last one.
    pub next_kind: Option<SegmentKind>,
    /// `true` when the whole session is finished.
    pub session_complete: bool,
    /// The engine snapshot right after the completion.
    pub snapshot: TimerSnapshot,
}

/// Commands pushed from the tray to the React shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UiCommand {
    /// Toggle between the normal and the mini window layout.
    ToggleMini,
    /// Toggle the normal view's always-on-top flag.
    TogglePin,
    /// Show and focus the main window.
    ShowWindow,
}

/// Payload of [`EVENT_UI_COMMAND`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiCommandPayload {
    /// The action the shell should perform.
    pub command: UiCommand,
}

/// Emits the current snapshot.
pub fn emit_timer_snapshot(app: &AppHandle, snapshot: &TimerSnapshot) {
    emit(app, EVENT_TIMER_SNAPSHOT, snapshot.clone());
}

/// Emits a high frequency tick payload built from a snapshot.
pub fn emit_timer_tick(app: &AppHandle, snapshot: &TimerSnapshot, auto_advancing: bool) {
    emit(
        app,
        EVENT_TIMER_TICK,
        TickPayload {
            remaining_ms: snapshot.remaining_ms,
            progress: snapshot.progress,
            auto_advancing,
        },
    );
}

/// Emits the segment-completed event.
pub fn emit_segment_completed(app: &AppHandle, payload: SegmentCompletedPayload) {
    emit(app, EVENT_SEGMENT_COMPLETED, payload);
}

/// Emits the settings-changed event (used by the tray's always-on-top toggle).
pub fn emit_settings_changed(app: &AppHandle, settings: &AppSettings) {
    emit(app, EVENT_SETTINGS_CHANGED, settings.clone());
}

/// Emits a UI command for the shell.
pub fn emit_ui_command(app: &AppHandle, command: UiCommand) {
    emit(app, EVENT_UI_COMMAND, UiCommandPayload { command });
}

/// Publishes everything that follows from one engine tick: the completion event
/// and its notification, the snapshot event for a state transition, and a tick
/// payload while the engine is counting down.
pub fn publish_update(app: &AppHandle, settings: &AppSettings, update: &TimerUpdate) {
    if let Some(completion) = &update.tick.completion {
        emit_segment_completed(
            app,
            SegmentCompletedPayload {
                completed_kind: completion.kind,
                next_kind: completion.next_kind,
                session_complete: completion.session_complete,
                snapshot: update.snapshot.clone(),
            },
        );
        notify::segment_completed(app, settings, completion, &update.snapshot);
    }

    if update.tick.transitioned {
        emit_timer_snapshot(app, &update.snapshot);
    }

    if update.counting {
        emit_timer_tick(app, &update.snapshot, update.auto_advancing);
    }
}

/// Event emission must never bring down the timer: IPC errors only produce a
/// log line.
fn emit<S: Serialize + Clone>(app: &AppHandle, event: &str, payload: S) {
    if let Err(error) = app.emit(event, payload) {
        log::warn!("failed to emit {event}: {error}");
    }
}
