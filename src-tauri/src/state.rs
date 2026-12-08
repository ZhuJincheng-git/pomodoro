//! Shared application state and the orchestration between the pure engine, the
//! stores and the IPC/event layer.
//!
//! [`AppState`] is managed by Tauri and accessed from the command handlers, the
//! tray event handler and the single background tick thread. All mutable data
//! lives behind small locks; no lock is held while a Tauri window or menu
//! operation runs (the tray is only touched by [`AppState::sync_tray`], which is
//! called from the tick thread).
//!
//! Lock order, where more than one lock is needed, is always
//! `settings -> engine -> history`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, RwLock};
use std::time::SystemTime;

use tauri::AppHandle;

use crate::engine::{EngineTick, SegmentCompletion, TimerEngine, TimerSnapshot};
use crate::events;
use crate::history::{self, HistoryStore, SessionRecord};
use crate::plugin_runtime;
use crate::settings::{self, AppSettings, WindowBounds};
use crate::tray::TrayHandles;

/// One engine advance, ready to be published to the frontend.
#[derive(Debug)]
pub struct TimerUpdate {
    /// Engine snapshot right before the tick was applied.
    ///
    /// Kept so the executable-plugin runtime can map the tick to hooks without
    /// racing another thread on the engine.
    pub before: TimerSnapshot,
    /// Engine snapshot after the tick.
    pub snapshot: TimerSnapshot,
    /// What the tick actually did.
    pub tick: EngineTick,
    /// `true` while the tick thread should keep publishing tick payloads.
    pub counting: bool,
    /// `true` while the engine is auto-advancing.
    pub auto_advancing: bool,
}

/// Outcome of [`AppState::update_settings`].
#[derive(Debug)]
pub struct SettingsOutcome {
    /// The sanitised settings that are now active.
    pub settings: AppSettings,
    /// `true` when the plan changed and the engine was rebuilt.
    pub plan_changed: bool,
}

/// The application state managed by Tauri.
pub struct AppState {
    settings: RwLock<AppSettings>,
    settings_path: PathBuf,
    history: Mutex<HistoryStore>,
    engine: Mutex<TimerEngine>,
    first_run: bool,
    quitting: AtomicBool,
    tray: Mutex<Option<TrayHandles>>,
}

impl AppState {
    /// Loads settings and history from disk and builds the initial engine.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the platform directories cannot be
    /// resolved.
    pub fn load(app: &AppHandle) -> Result<Self, String> {
        let data_dir = crate::storage_location::data_root(app)?;

        let settings_path = data_dir.join("settings.json");
        let (settings, first_run) = settings::load(&settings_path);
        let history = HistoryStore::load(data_dir.join("sessions.json"));
        let engine = TimerEngine::new(
            settings.total_min,
            settings.effective_rhythm(),
            settings.auto_start_breaks,
            settings.auto_start_focus,
        );
        log::info!(
            "settings loaded from {} (firstRun: {first_run})",
            settings_path.display()
        );

        Ok(Self {
            settings: RwLock::new(settings),
            settings_path,
            history: Mutex::new(history),
            engine: Mutex::new(engine),
            first_run,
            quitting: AtomicBool::new(false),
            tray: Mutex::new(None),
        })
    }

    /// A copy of the current settings.
    pub fn settings_snapshot(&self) -> AppSettings {
        self.settings
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// `true` when no settings file existed on startup.
    pub const fn first_run(&self) -> bool {
        self.first_run
    }

    /// `true` once the app has started shutting down.
    pub fn is_quitting(&self) -> bool {
        self.quitting.load(Ordering::SeqCst)
    }

    /// Marks the app as shutting down so close-to-tray handling stops trapping
    /// the exit.
    pub fn mark_quitting(&self) {
        self.quitting.store(true, Ordering::SeqCst);
    }

    /// Installs the tray icon handles created during setup.
    pub fn install_tray(&self, handles: TrayHandles) {
        let mut tray = self.tray.lock().unwrap_or_else(PoisonError::into_inner);
        if tray.is_some() {
            log::warn!("a tray icon was already installed; replacing it");
        }
        *tray = Some(handles);
    }

    /// Keeps the tray tooltip, menu labels and check states in sync.
    pub fn sync_tray(
        &self,
        snapshot: &TimerSnapshot,
        settings: &AppSettings,
        auto_advancing: bool,
    ) {
        let tray = self.tray.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handles) = tray.as_ref() {
            handles.sync(snapshot, settings, auto_advancing);
        }
    }

    /// The current engine snapshot.
    pub fn snapshot(&self) -> TimerSnapshot {
        let engine = self.lock_engine();
        engine.snapshot(SystemTime::now())
    }

    /// Advances the engine to `now`, persisting any completed segment.
    ///
    /// Side effects that need a Tauri handle (events, notification, tray) are
    /// published by the caller with [`crate::events::publish_update`], which also
    /// forwards the engine transition to the plugin runtime through
    /// [`crate::plugin_runtime::observe_transition`].
    pub fn advance(&self, now: SystemTime) -> TimerUpdate {
        let settings = self.settings_snapshot();
        let (before, tick, snapshot, counting, auto_advancing) = {
            let mut engine = self.lock_engine();
            let before = engine.snapshot(now);
            let tick = engine.tick(now);
            let snapshot = engine.snapshot(now);
            let counting = engine.is_counting();
            let auto_advancing = engine.auto_advancing();
            (before, tick, snapshot, counting, auto_advancing)
        };

        if let Some(completion) = &tick.completion {
            log::info!(
                "completed {} segment ({} ms)",
                completion.kind.as_str(),
                completion.duration_ms
            );
            append_completion(
                &settings,
                &mut self.lock_history(),
                completion,
                snapshot.plan_total_min,
            );
        }

        TimerUpdate {
            before,
            snapshot,
            tick,
            counting,
            auto_advancing,
        }
    }

    /// Runs a timer operation and publishes the resulting state.
    ///
    /// The engine is first advanced to the present so that a command arriving
    /// just after a deadline always observes the completion, then `operation` is
    /// applied and the fresh snapshot is returned and emitted. Both engine
    /// changes are forwarded to the plugin runtime as timer transition hooks.
    ///
    /// # Errors
    ///
    /// Forwards the error returned by `operation` (for example an out-of-range
    /// segment index).
    pub fn run_timer_op<F>(&self, app: &AppHandle, operation: F) -> Result<TimerSnapshot, String>
    where
        F: FnOnce(&mut TimerEngine, SystemTime) -> Result<(), String>,
    {
        let now = SystemTime::now();
        let update = self.advance(now);
        let settings = self.settings_snapshot();
        events::publish_update(app, &settings, &update);
        plugin_runtime::observe_transition(app, &update.before, &update.snapshot);

        let before = update.snapshot;
        let snapshot = {
            let mut engine = self.lock_engine();
            operation(&mut engine, now)?;
            engine.snapshot(now)
        };
        events::emit_timer_snapshot(app, &snapshot);
        plugin_runtime::observe_transition(app, &before, &snapshot);
        Ok(snapshot)
    }

    /// Validates, persists and applies new settings.
    ///
    /// `windowBounds` is always ignored and the stored geometry is preserved;
    /// geometry is written through [`AppState::save_window_bounds`]. Changing
    /// the plan rebuilds the engine and resets the session progression, while
    /// the behaviour switches are applied live.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the settings file cannot be
    /// written.
    pub fn update_settings(
        &self,
        incoming: AppSettings,
        now: SystemTime,
    ) -> Result<SettingsOutcome, String> {
        let mut guard = self
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let previous = guard.clone();
        let mut next = incoming.sanitized();
        next.window_bounds = previous.window_bounds;

        let plan_changed = previous.total_min != next.total_min
            || previous.rhythm_id != next.rhythm_id
            || previous.custom_rhythm != next.custom_rhythm;

        settings::save(&self.settings_path, &next)?;

        {
            let mut engine = self.lock_engine();
            engine.set_auto_start(next.auto_start_breaks, next.auto_start_focus, now);
            if plan_changed {
                engine.rebuild(next.total_min, next.effective_rhythm());
            }
        }

        *guard = next.clone();
        drop(guard);

        log::info!(
            "settings updated (plan changed: {plan_changed}, totalMin: {})",
            next.total_min
        );
        Ok(SettingsOutcome {
            settings: next,
            plan_changed,
        })
    }

    /// Persists the main window geometry.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the settings file cannot be
    /// written.
    pub fn save_window_bounds(&self, bounds: WindowBounds) -> Result<(), String> {
        let mut guard = self
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let mut next = guard.clone();
        next.window_bounds = Some(bounds.sanitized());
        settings::save(&self.settings_path, &next)?;
        *guard = next;
        Ok(())
    }

    /// The recorded sessions, newest first.
    pub fn history_list(&self) -> Vec<SessionRecord> {
        self.lock_history().newest_first()
    }

    /// Deletes every recorded session.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the history file cannot be written.
    pub fn history_clear(&self) -> Result<(), String> {
        self.lock_history().clear()
    }

    /// Exports the session history as CSV and returns the number of data rows.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the path is empty or the file
    /// cannot be written.
    pub fn export_sessions_csv(&self, path: &str) -> Result<usize, String> {
        let path = path.trim();
        if path.is_empty() {
            return Err("the export path is empty".to_string());
        }
        self.lock_history().export_csv(std::path::Path::new(path))
    }

    fn lock_engine(&self) -> MutexGuard<'_, TimerEngine> {
        self.engine.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_history(&self) -> MutexGuard<'_, HistoryStore> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Appends a completed segment to the history unless the "data statistics"
/// switch ([`AppSettings::record_stats`]) is off.
///
/// Focused time and reminders are handled independently, so disabling
/// statistics only stops the persisted history from growing.
fn append_completion(
    settings: &AppSettings,
    history: &mut HistoryStore,
    completion: &SegmentCompletion,
    plan_total_min: u32,
) {
    if !settings.record_stats {
        return;
    }
    let record = history::record_from_completion(completion, plan_total_min, settings.rhythm_id);
    if let Err(error) = history.append(record) {
        log::warn!("failed to persist session history: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::append_completion;
    use crate::engine::{SegmentCompletion, SegmentKind};
    use crate::history::HistoryStore;
    use crate::settings::AppSettings;
    use crate::store::TempDir;
    use std::time::{Duration, SystemTime};

    fn completion() -> SegmentCompletion {
        let ended_at = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        SegmentCompletion {
            kind: SegmentKind::Focus,
            duration_ms: 25 * 60 * 1000,
            started_at: ended_at - Duration::from_millis(25 * 60 * 1000),
            ended_at,
            next_kind: Some(SegmentKind::ShortBreak),
            session_complete: false,
        }
    }

    #[test]
    fn completions_are_recorded_when_statistics_are_enabled() {
        let directory = TempDir::new("state-history-on");
        let path = directory.path().join("sessions.json");
        let mut history = HistoryStore::load(path.clone());
        append_completion(&AppSettings::default(), &mut history, &completion(), 60);

        assert_eq!(history.len(), 1);
        let records = history.newest_first();
        assert_eq!(records[0].kind, SegmentKind::Focus);
        assert_eq!(records[0].duration_sec, 1500);
        assert_eq!(records[0].plan_total_min, 60);
        assert_eq!(records[0].rhythm_id, AppSettings::default().rhythm_id);

        let reloaded = HistoryStore::load(path);
        assert_eq!(reloaded.len(), 1, "the record must be persisted");
    }

    #[test]
    fn completions_are_not_recorded_when_statistics_are_disabled() {
        let directory = TempDir::new("state-history-off");
        let path = directory.path().join("sessions.json");
        let settings = AppSettings {
            record_stats: false,
            ..AppSettings::default()
        };
        let mut history = HistoryStore::load(path.clone());
        append_completion(&settings, &mut history, &completion(), 60);

        assert!(history.is_empty());
        assert!(
            !path.exists(),
            "disabling statistics must not write a history file"
        );
    }
}
