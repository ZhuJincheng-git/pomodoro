//! Runtime for executable plugins: event dispatch, process spawning, heartbeat
//! scheduling and timer transition observation.
//!
//! [`PluginRuntime`] is managed by Tauri and initialised during `setup`, after
//! the settings and the [`AppState`] have been loaded. It holds a snapshot of
//! the installed manifests and the list of **enabled and trusted** plugins with
//! executable code:
//!
//! ```text
//! enabled = settings.plugins[id] == true
//!        && settings.trustedPlugins[id] == true
//!        && manifest.code != null
//! ```
//!
//! [`PluginRuntime::reload`] rescans the manifests and rebuilds that list; it is
//! called at startup, after `update_settings` and after `plugins_list`.
//!
//! # Dispatch
//!
//! [`dispatch`] fans one hook out to every enabled plugin that subscribed to it:
//!
//! - `javascript` plugins receive `orbit://plugin-event`
//!   ([`crate::events::EVENT_PLUGIN_EVENT`]) with
//!   [`PluginEventPayload`], which the shell forwards to its sandboxed worker;
//! - `executable` plugins are spawned as operating system processes. The
//!   environment contract is documented on the private `spawn_executable`
//!   helper (`ORBIT_PLUGIN_ID`, `ORBIT_PLUGIN_DIR`, `ORBIT_PLUGIN_DATA`,
//!   `ORBIT_EVENT`, `ORBIT_PAYLOAD`, plus the payload on standard input).
//!
//! Dispatch never blocks the caller and never panics: a spawn failure or a
//! timeout only produces a warning.
//!
//! # Heartbeats
//!
//! One background thread ([`spawn_heartbeat_thread`]) wakes up every second and
//! fires the heartbeat of every enabled plugin that subscribed to
//! [`PluginHook::Heartbeat`] and declared a [`PluginHeartbeat`]. `periodic`
//! heartbeats use a fixed interval; `normal` heartbeats draw
//! `mean + stddev * z` with `z` from a Box–Muller transform on top of a seeded
//! xorshift generator, clipped to `[minSec, maxSec]`. The next due time is drawn
//! again after each fire. The thread stops when the runtime is shut down
//! ([`PluginRuntime::shutdown`], driven by `RunEvent::ExitRequested` / `Exit`).
//!
//! # Timer transitions
//!
//! [`observe_transition`] compares the [`TimerSnapshot`] before and after an
//! engine change and dispatches the matching hooks ([`transition_events`] is the
//! pure, unit-tested mapping): `timer.started`, `timer.paused`, `timer.resumed`,
//! `focus.started` / `break.started`, `focus.completed` / `break.completed` and
//! `session.completed`.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::engine::{SegmentKind, TimerSnapshot, TimerStatus};
use crate::events::EVENT_PLUGIN_EVENT;
use crate::plugins::{
    self, HeartbeatMode, InstalledPlugin, PluginCode, PluginCodeRuntime, PluginHeartbeat,
    PluginHook,
};
use crate::settings::AppSettings;
use crate::state::AppState;

/// How often the heartbeat thread wakes up.
const HEARTBEAT_TICK: Duration = Duration::from_secs(1);
/// How long an executable plugin may run before it is killed.
const EXECUTABLE_TIMEOUT: Duration = Duration::from_secs(15);
/// Poll cadence while supervising an executable plugin.
const EXECUTABLE_POLL: Duration = Duration::from_millis(50);
/// Windows process creation flag that suppresses a console window.
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// One plugin whose executable code is enabled, trusted and ready to run.
#[derive(Debug, Clone, PartialEq)]
pub struct EnabledPlugin {
    /// Plugin id.
    pub id: String,
    /// Plugin folder; the working directory of executable entries.
    pub dir: PathBuf,
    /// Validated executable part of the manifest.
    pub code: PluginCode,
    /// Numeric value of `code.heartbeat.interval_setting` from the saved plugin
    /// settings, when present and valid. It overrides `intervalSec` for
    /// periodic heartbeats; invalid or missing values fall back to the manifest.
    pub heartbeat_interval_override: Option<f64>,
}

/// Wire payload of [`crate::events::EVENT_PLUGIN_EVENT`].
///
/// This is `PluginEventPayload` in `src/types/contract.ts`; `payload` is the
/// JSON-encoded hook payload as a string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginEventPayload {
    /// Id of the plugin the event is meant for.
    pub plugin_id: String,
    /// Hook name.
    pub event: PluginHook,
    /// JSON-encoded payload of the hook.
    pub payload: String,
}

/// One hook produced by [`transition_events`].
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionEvent {
    /// Hook to dispatch.
    pub hook: PluginHook,
    /// JSON object payload (already camelCase).
    pub payload: serde_json::Value,
}

/// The mutable part of the runtime, protected by one read/write lock.
#[derive(Debug)]
struct RuntimeState {
    /// Snapshot of all installed manifests.
    installed: Vec<InstalledPlugin>,
    /// Enabled and trusted plugins that have executable code.
    enabled: Vec<EnabledPlugin>,
    /// Folder holding the per-plugin storage documents.
    data_dir: PathBuf,
}

/// Tauri-managed executable-plugin runtime.
///
/// See the [module documentation](self) for the lifecycle. The runtime is
/// created and managed during `setup`, reloaded when the environment changes and
/// shut down when the application exits.
pub struct PluginRuntime {
    state: RwLock<RuntimeState>,
    heartbeat: Mutex<HeartbeatState>,
    shutdown: Arc<AtomicBool>,
}

impl PluginRuntime {
    /// Creates an empty runtime and resolves the plugin data folder.
    ///
    /// Call [`PluginRuntime::reload`] afterwards to scan the installed plugins.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the app config directory cannot be
    /// resolved.
    pub fn new(app: &AppHandle) -> Result<Self, String> {
        let data_dir = crate::plugin_storage::plugin_data_dir(app)?;
        Ok(Self {
            state: RwLock::new(RuntimeState {
                installed: Vec::new(),
                enabled: Vec::new(),
                data_dir,
            }),
            heartbeat: Mutex::new(HeartbeatState::new(
                seed_from_system_time(SystemTime::now()),
            )),
            shutdown: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Rescans the installed manifests and applies the current settings.
    ///
    /// Plugins that are no longer installed, enabled or trusted lose their
    /// heartbeat schedule; newly enabled plugins are scheduled relative to
    /// `now`.
    ///
    /// # Errors
    ///
    /// Returns a human readable message when the manifests cannot be scanned or
    /// the application state is not managed yet.
    pub fn reload(&self, app: &AppHandle) -> Result<(), String> {
        let installed = plugins::scan_installed(app)?;
        let Some(state) = app.try_state::<AppState>() else {
            return Err("the application state is not initialised yet".to_string());
        };
        let settings = state.settings_snapshot();
        let enabled = select_enabled(&installed, &settings);
        let count = enabled.len();
        {
            let mut guard = self.write_state();
            guard.installed = installed;
            guard.enabled = enabled.clone();
        }
        self.lock_heartbeat()
            .sync(&enabled, Instant::now(), SystemTime::now());
        log::info!(
            "plugin runtime reloaded: {} installed plugin(s), {count} executable plugin(s) enabled and trusted",
            self.read_state().installed.len()
        );
        Ok(())
    }

    /// The snapshot of the installed manifests the runtime is using.
    pub fn installed(&self) -> Vec<InstalledPlugin> {
        self.read_state().installed.clone()
    }

    /// The currently enabled and trusted executable plugins.
    pub fn enabled(&self) -> Vec<EnabledPlugin> {
        self.read_state().enabled.clone()
    }

    /// Marks the runtime as shutting down; the heartbeat thread stops and no new
    /// events are dispatched.
    pub fn shutdown(&self) {
        self.shutdown.store(true, Ordering::SeqCst);
    }

    /// `true` once [`PluginRuntime::shutdown`] was called.
    pub fn is_shutting_down(&self) -> bool {
        self.shutdown.load(Ordering::SeqCst)
    }

    /// A handle to the shutdown flag, shared with the heartbeat thread.
    fn shutdown_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.shutdown)
    }

    /// Sends one hook to a single enabled plugin.
    fn dispatch_to(&self, app: &AppHandle, plugin_id: &str, hook: PluginHook, payload: &str) {
        let Some(plugin) = self
            .read_state()
            .enabled
            .iter()
            .find(|plugin| plugin.id == plugin_id)
            .cloned()
        else {
            return;
        };
        if !plugin.code.hooks.contains(&hook) {
            return;
        }
        match plugin.code.runtime {
            PluginCodeRuntime::JavaScript => {
                let event = PluginEventPayload {
                    plugin_id: plugin.id,
                    event: hook,
                    payload: payload.to_string(),
                };
                if let Err(error) = app.emit(EVENT_PLUGIN_EVENT, event) {
                    log::warn!("failed to emit {EVENT_PLUGIN_EVENT}: {error}");
                }
            }
            PluginCodeRuntime::Executable => {
                let data_dir = self.read_state().data_dir.clone();
                spawn_executable(&plugin, hook, payload, &data_dir);
            }
        }
    }

    /// Fires the heartbeats that are due at `now`.
    fn fire_due_heartbeats(&self, app: &AppHandle) {
        let enabled = self.enabled();
        if enabled.is_empty() {
            return;
        }
        let now = Instant::now();
        let wall_now = SystemTime::now();
        let fires = self.lock_heartbeat().take_due(&enabled, now, wall_now);
        for fire in fires {
            let payload = serde_json::json!({
                "dueAt": iso8601_utc(fire.due_at),
                "intervalSec": fire.interval_sec,
            })
            .to_string();
            self.dispatch_to(app, &fire.plugin_id, PluginHook::Heartbeat, &payload);
        }
    }

    fn read_state(&self) -> RwLockReadGuard<'_, RuntimeState> {
        self.state.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write_state(&self) -> RwLockWriteGuard<'_, RuntimeState> {
        self.state.write().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_heartbeat(&self) -> MutexGuard<'_, HeartbeatState> {
        self.heartbeat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Sends a hook to every enabled plugin that subscribed to it.
///
/// JavaScript plugins receive [`crate::events::EVENT_PLUGIN_EVENT`]; executable
/// plugins are spawned in the background. Dispatch never blocks and never
/// panics; a missing runtime only produces a warning.
pub fn dispatch(app: &AppHandle, hook: PluginHook, payload_json: &str) {
    let Some(runtime) = app.try_state::<PluginRuntime>() else {
        log::warn!(
            "the plugin runtime is not initialised; dropping a {:?} event",
            hook.as_str()
        );
        return;
    };
    if runtime.is_shutting_down() {
        return;
    }
    let ids: Vec<String> = runtime
        .read_state()
        .enabled
        .iter()
        .filter(|plugin| plugin.code.hooks.contains(&hook))
        .map(|plugin| plugin.id.clone())
        .collect();
    for id in ids {
        runtime.dispatch_to(app, &id, hook, payload_json);
    }
}

/// Reloads the runtime managed by `app`, if any.
///
/// This is a convenience wrapper for [`PluginRuntime::reload`] that tolerates a
/// missing runtime (for example very early startup or a unit test).
pub fn reload(app: &AppHandle) {
    let Some(runtime) = app.try_state::<PluginRuntime>() else {
        return;
    };
    if let Err(error) = runtime.reload(app) {
        log::warn!("failed to reload the plugin runtime: {error}");
    }
}

/// Emits the one-shot `app.started` hook.
///
/// Called once during `setup`, after the runtime was initialised.
pub fn dispatch_app_started(app: &AppHandle) {
    let payload = serde_json::json!({
        "appVersion": env!("CARGO_PKG_VERSION"),
        "startedAt": iso8601_utc(SystemTime::now()),
    })
    .to_string();
    dispatch(app, PluginHook::AppStarted, &payload);
}

/// Spawns the heartbeat thread for the runtime managed by `app`.
///
/// The thread wakes up once a second and stops when the runtime is shut down.
/// A missing runtime or a failed thread spawn is logged, never fatal.
pub fn spawn_heartbeat_thread(app: &AppHandle) {
    let Some(runtime) = app.try_state::<PluginRuntime>() else {
        log::warn!("the plugin runtime is not initialised; not starting the heartbeat thread");
        return;
    };
    let shutdown = runtime.shutdown_flag();
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("orbit-plugin-heartbeat".to_string())
        .spawn(move || heartbeat_loop(app, shutdown));
    if let Err(error) = spawned {
        log::error!("failed to start the plugin heartbeat thread: {error}");
    }
}

/// Heartbeat thread body; stops as soon as the shutdown flag is set.
fn heartbeat_loop(app: AppHandle, shutdown: Arc<AtomicBool>) {
    log::info!("plugin heartbeat thread started ({HEARTBEAT_TICK:?} cadence)");
    while !shutdown.load(Ordering::SeqCst) {
        std::thread::sleep(HEARTBEAT_TICK);
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        let Some(runtime) = app.try_state::<PluginRuntime>() else {
            log::warn!("the plugin runtime disappeared; stopping the heartbeat thread");
            break;
        };
        runtime.fire_due_heartbeats(&app);
    }
    log::info!("plugin heartbeat thread stopped");
}

/// Builds the enabled-and-trusted plugin list from the manifests and settings.
///
/// A plugin is executable only when it has a `"code"` block, is enabled in
/// [`AppSettings::plugins`] **and** explicitly trusted in
/// [`AppSettings::trusted_plugins`].
fn select_enabled(installed: &[InstalledPlugin], settings: &AppSettings) -> Vec<EnabledPlugin> {
    installed
        .iter()
        .filter(|plugin| {
            is_flag_set(&settings.plugins, &plugin.entry.id)
                && is_flag_set(&settings.trusted_plugins, &plugin.entry.id)
        })
        .filter_map(|plugin| {
            let code = plugin.entry.code.clone()?;
            let heartbeat_interval_override = code
                .heartbeat
                .as_ref()
                .and_then(|heartbeat| heartbeat.interval_setting.as_deref())
                .and_then(|key| {
                    settings
                        .plugin_settings
                        .get(&plugin.entry.id)
                        .and_then(|values| values.get(key))
                        .and_then(serde_json::Value::as_f64)
                })
                .filter(|value| {
                    value.is_finite()
                        && (crate::plugins::HEARTBEAT_INTERVAL_MIN_SEC
                            ..=crate::plugins::HEARTBEAT_MAX_SEC)
                            .contains(value)
                });
            Some(EnabledPlugin {
                id: plugin.entry.id.clone(),
                dir: plugin.dir.clone(),
                code,
                heartbeat_interval_override,
            })
        })
        .collect()
}

/// `true` when `flags` explicitly maps `id` to `true`.
fn is_flag_set(flags: &BTreeMap<String, bool>, id: &str) -> bool {
    flags.get(id).copied().unwrap_or(false)
}

/// Spawns one executable plugin process and supervises it in the background.
///
/// The environment contract of the child process:
///
/// | variable           | value |
/// | ------------------ | ----- |
/// | `ORBIT_PLUGIN_ID`  | plugin id |
/// | `ORBIT_PLUGIN_DIR` | absolute plugin folder (also the working directory) |
/// | `ORBIT_PLUGIN_DATA`| absolute `<app_config_dir>/plugin-data/<id>` folder |
/// | `ORBIT_EVENT`      | hook name, for example `timer.started` |
/// | `ORBIT_PAYLOAD`    | JSON payload of the event |
///
/// The same JSON is also written to the process' standard input, which is then
/// closed. Standard output and standard error are discarded and the process is
/// killed if it runs for longer than [`EXECUTABLE_TIMEOUT`].
fn spawn_executable(plugin: &EnabledPlugin, hook: PluginHook, payload: &str, data_dir: &Path) {
    let entry = plugin.dir.join(&plugin.code.entry);
    // Each plugin gets its own data folder; scripts may freely write files
    // there and the JS key/value store lives in the same isolated namespace.
    let plugin_data_dir = data_dir.join(&plugin.id);
    if let Err(error) = std::fs::create_dir_all(&plugin_data_dir) {
        log::warn!(
            "failed to create the data folder of plugin {:?}: {error}",
            plugin.id
        );
    }

    let mut command = match &plugin.code.interpreter {
        Some(interpreter) => {
            let mut command = Command::new(interpreter);
            command.arg(entry);
            command
        }
        None => Command::new(entry),
    };
    command
        .args(&plugin.code.args)
        .current_dir(&plugin.dir)
        .env("ORBIT_PLUGIN_ID", &plugin.id)
        .env("ORBIT_PLUGIN_DIR", &plugin.dir)
        .env("ORBIT_PLUGIN_DATA", &plugin_data_dir)
        .env("ORBIT_EVENT", hook.as_str())
        .env("ORBIT_PAYLOAD", payload)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            log::warn!(
                "failed to spawn executable plugin {:?} for {:?}: {error}",
                plugin.id,
                hook.as_str()
            );
            return;
        }
    };

    if let Some(mut stdin) = child.stdin.take()
        && let Err(error) = stdin
            .write_all(payload.as_bytes())
            .and_then(|()| stdin.flush())
    {
        log::warn!(
            "failed to write the payload to executable plugin {:?}: {error}",
            plugin.id
        );
    }

    let id = plugin.id.clone();
    let supervisor_id = id.clone();
    let spawned = std::thread::Builder::new()
        .name(format!("orbit-plugin-{id}"))
        .spawn(move || supervise_executable(child, &supervisor_id, hook));
    if let Err(error) = spawned {
        log::warn!("failed to start the supervisor of plugin {id:?}: {error}");
    }
}

/// Waits for an executable plugin to finish and kills it after the timeout.
fn supervise_executable(mut child: Child, id: &str, hook: PluginHook) {
    let deadline = Instant::now() + EXECUTABLE_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => return,
            Ok(None) => {}
            Err(error) => {
                log::warn!("failed to wait for executable plugin {id:?}: {error}");
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
        }
        if Instant::now() >= deadline {
            log::warn!(
                "executable plugin {id:?} ran longer than {EXECUTABLE_TIMEOUT:?} for {:?}; killing it",
                hook.as_str()
            );
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
        std::thread::sleep(EXECUTABLE_POLL);
    }
}

/// Formats a wall-clock instant as an ISO-8601 UTC timestamp with milliseconds.
fn iso8601_utc(time: SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(time).to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

// ---------------------------------------------------------------------------
// Heartbeat scheduling
// ---------------------------------------------------------------------------

/// xorshift64 pseudo-random generator used by the `normal` heartbeat mode.
///
/// The algorithm is deliberately tiny and dependency-free; the seed is derived
/// from [`SystemTime`] at startup but can be injected for deterministic tests.
#[derive(Debug, Clone)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// Creates a generator from `seed`; a zero seed is replaced by a fixed
    /// non-zero constant so the sequence never degenerates.
    pub const fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// Next raw 64-bit value.
    fn next_u64(&mut self) -> u64 {
        let mut value = self.state;
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        self.state = value;
        value
    }

    /// Uniform value in `[0, 1)` with 53 bits of precision.
    fn next_f64(&mut self) -> f64 {
        // 53 is exact in an f64 mantissa; dividing by 2^53 yields [0, 1).
        (self.next_u64() >> 11) as f64 / 9_007_199_254_740_992.0
    }

    /// A normally distributed value with the given mean and standard deviation.
    ///
    /// Uses the Box–Muller transform; `u1` is shifted into `(0, 1]` so the
    /// logarithm is always defined.
    fn normal(&mut self, mean: f64, stddev: f64) -> f64 {
        let u1 = 1.0 - self.next_f64();
        let u2 = self.next_f64();
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        mean + stddev * z
    }
}

/// Seeds a generator from the wall clock (nanoseconds) mixed with the process
/// id so two instances started at the same instant do not share a sequence.
fn seed_from_system_time(now: SystemTime) -> u64 {
    let nanos = now
        .duration_since(UNIX_EPOCH)
        .map_or(0x5DEE_CE66_D1CE_4E5B, |duration| {
            u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
        });
    nanos ^ (u64::from(std::process::id()) << 32)
}

/// Draws the next heartbeat delay, in seconds.
///
/// `periodic` heartbeats always return `intervalSec`; `normal` heartbeats draw
/// `mean + stddev * z` and clip the result into `[minSec, maxSec]`.
pub fn heartbeat_delay_sec(heartbeat: &PluginHeartbeat, rng: &mut XorShift64) -> f64 {
    match heartbeat.mode {
        HeartbeatMode::Periodic => heartbeat.interval_sec,
        HeartbeatMode::Normal => rng
            .normal(heartbeat.mean_sec, heartbeat.stddev_sec)
            .clamp(heartbeat.min_sec, heartbeat.max_sec),
    }
}

/// One scheduled heartbeat.
#[derive(Debug, Clone, PartialEq)]
struct ScheduledHeartbeat {
    /// Monotonic instant at which the heartbeat becomes due.
    due: Instant,
    /// Wall-clock instant used for the `dueAt` payload field.
    due_at: SystemTime,
    /// Delay that produced this occurrence, in seconds.
    interval_sec: f64,
    /// Effective heartbeat configuration that produced this occurrence.
    config: PluginHeartbeat,
}

/// One heartbeat that fired.
#[derive(Debug, Clone, PartialEq)]
pub struct HeartbeatFire {
    /// Plugin the heartbeat belongs to.
    pub plugin_id: String,
    /// Wall-clock instant the heartbeat was due.
    pub due_at: SystemTime,
    /// Delay used for this occurrence, in seconds.
    pub interval_sec: f64,
}

/// Scheduling state of all heartbeat plugins.
#[derive(Debug)]
pub struct HeartbeatState {
    rng: XorShift64,
    scheduled: BTreeMap<String, ScheduledHeartbeat>,
}

impl HeartbeatState {
    /// Creates an empty scheduler with the given RNG seed.
    pub fn new(seed: u64) -> Self {
        Self {
            rng: XorShift64::new(seed),
            scheduled: BTreeMap::new(),
        }
    }

    /// Rebuilds the schedules for `enabled`.
    ///
    /// Newly eligible plugins are scheduled relative to `now`; plugins that are
    /// no longer eligible are dropped; already scheduled plugins keep their next
    /// due time.
    pub fn sync(&mut self, enabled: &[EnabledPlugin], now: Instant, wall_now: SystemTime) {
        let mut scheduled = BTreeMap::new();
        for plugin in enabled {
            if !is_heartbeat_plugin(plugin) {
                continue;
            }
            let Some(heartbeat) = effective_heartbeat(plugin) else {
                continue;
            };
            if let Some(existing) = self
                .scheduled
                .get(&plugin.id)
                .filter(|existing| existing.config == heartbeat)
            {
                scheduled.insert(plugin.id.clone(), existing.clone());
                continue;
            }
            let delay = heartbeat_delay_sec(&heartbeat, &mut self.rng);
            scheduled.insert(
                plugin.id.clone(),
                scheduled_from(now, wall_now, delay, heartbeat),
            );
        }
        self.scheduled = scheduled;
    }

    /// Removes and returns every heartbeat that is due at `now`.
    ///
    /// Each fired heartbeat draws its next delay immediately, so a slow tick can
    /// never pile up missed occurrences.
    pub fn take_due(
        &mut self,
        enabled: &[EnabledPlugin],
        now: Instant,
        wall_now: SystemTime,
    ) -> Vec<HeartbeatFire> {
        let mut fires = Vec::new();
        for plugin in enabled {
            if !is_heartbeat_plugin(plugin) {
                continue;
            }
            let Some(heartbeat) = effective_heartbeat(plugin) else {
                continue;
            };
            let Some(scheduled) = self.scheduled.get(&plugin.id) else {
                continue;
            };
            if now < scheduled.due {
                continue;
            }
            fires.push(HeartbeatFire {
                plugin_id: plugin.id.clone(),
                due_at: scheduled.due_at,
                interval_sec: scheduled.interval_sec,
            });
            let delay = heartbeat_delay_sec(&heartbeat, &mut self.rng);
            self.scheduled.insert(
                plugin.id.clone(),
                scheduled_from(now, wall_now, delay, heartbeat),
            );
        }
        fires
    }

    /// The next due instant of one plugin, if it is scheduled.
    pub fn next_due(&self, plugin_id: &str) -> Option<Instant> {
        self.scheduled.get(plugin_id).map(|scheduled| scheduled.due)
    }

    /// Number of scheduled heartbeats.
    pub fn len(&self) -> usize {
        self.scheduled.len()
    }

    /// `true` when no heartbeat is scheduled.
    pub fn is_empty(&self) -> bool {
        self.scheduled.is_empty()
    }
}

/// Builds one schedule entry from a delay in seconds.
fn scheduled_from(
    now: Instant,
    wall_now: SystemTime,
    delay: f64,
    config: PluginHeartbeat,
) -> ScheduledHeartbeat {
    let duration = Duration::from_secs_f64(delay.max(0.0));
    ScheduledHeartbeat {
        due: now + duration,
        due_at: wall_now + duration,
        interval_sec: delay,
        config,
    }
}

/// Resolves the heartbeat that actually drives scheduling.
///
/// A valid numeric plugin setting overrides the manifest's periodic
/// `intervalSec`; every other field keeps its manifest value.
fn effective_heartbeat(plugin: &EnabledPlugin) -> Option<PluginHeartbeat> {
    let mut heartbeat = plugin.code.heartbeat.clone()?;
    if heartbeat.mode == HeartbeatMode::Periodic
        && let Some(interval_sec) = plugin.heartbeat_interval_override
    {
        heartbeat.interval_sec = interval_sec;
    }
    Some(heartbeat)
}

/// `true` when a plugin wants and supports heartbeat scheduling.
fn is_heartbeat_plugin(plugin: &EnabledPlugin) -> bool {
    plugin.code.runtime == PluginCodeRuntime::Executable
        && plugin.code.heartbeat.is_some()
        && plugin.code.hooks.contains(&PluginHook::Heartbeat)
}

// ---------------------------------------------------------------------------
// Timer transition observation
// ---------------------------------------------------------------------------

/// Maps a before/after snapshot pair to the hooks that must be dispatched.
///
/// The mapping is pure so it can be unit-tested without a Tauri application:
///
/// - a running segment that finished (the status became `segmentComplete` /
///   `sessionComplete`, or the index moved while running) produces
///   `focus.completed` / `break.completed` from the **before** snapshot, and
///   `session.completed` when the status became `sessionComplete`;
/// - `idle -> running` produces `timer.started` plus `focus.started` /
///   `break.started` for the new segment;
/// - `segmentComplete -> running` (auto-advance) and `sessionComplete -> running`
///   (new session) produce the same start hooks;
/// - `running -> paused` produces `timer.paused`, `paused -> running` produces
///   `timer.resumed`.
///
/// Every payload contains at least `status`, `remainingMs`, `index`, `kind`,
/// `planTotalMin` and the full camelCase `snapshot` after the transition.
pub fn transition_events(before: &TimerSnapshot, after: &TimerSnapshot) -> Vec<TransitionEvent> {
    let mut events = Vec::new();
    let before_kind = segment_kind(before, before.index);

    let finished = before.status == TimerStatus::Running
        && (matches!(
            after.status,
            TimerStatus::SegmentComplete | TimerStatus::SessionComplete
        ) || (after.status == TimerStatus::Running && before.index != after.index));
    if finished {
        events.push(TransitionEvent {
            hook: completed_hook(before_kind),
            payload: completed_payload(before, after, before_kind),
        });
        if before.status != TimerStatus::SessionComplete
            && after.status == TimerStatus::SessionComplete
        {
            events.push(TransitionEvent {
                hook: PluginHook::SessionCompleted,
                payload: completed_payload(before, after, before_kind),
            });
        }
    }

    match (before.status, after.status) {
        (TimerStatus::Running, TimerStatus::Paused) => {
            events.push(TransitionEvent {
                hook: PluginHook::TimerPaused,
                payload: transition_payload(after, segment_kind(after, after.index)),
            });
        }
        (TimerStatus::Paused, TimerStatus::Running) => {
            events.push(TransitionEvent {
                hook: PluginHook::TimerResumed,
                payload: transition_payload(after, segment_kind(after, after.index)),
            });
        }
        (TimerStatus::Idle, TimerStatus::Running)
        | (TimerStatus::SegmentComplete, TimerStatus::Running)
        | (TimerStatus::SessionComplete, TimerStatus::Running) => {
            push_start_events(&mut events, after);
        }
        // A completion and the auto-advance into the next running segment may be
        // observed as one pair of snapshots; report the start of the new segment
        // as well.
        (TimerStatus::Running, TimerStatus::Running) if before.index != after.index => {
            push_start_events(&mut events, after);
        }
        _ => {}
    }

    events
}

/// Appends `timer.started` plus the segment-specific start hook.
fn push_start_events(events: &mut Vec<TransitionEvent>, after: &TimerSnapshot) {
    let kind = segment_kind(after, after.index);
    events.push(TransitionEvent {
        hook: PluginHook::TimerStarted,
        payload: transition_payload(after, kind),
    });
    events.push(TransitionEvent {
        hook: started_hook(kind),
        payload: transition_payload(after, kind),
    });
}

/// Dispatches every hook produced by [`transition_events`].
///
/// This is called from the timer command path, from the 200 ms tick thread and
/// from `update_settings`; it never blocks and never panics.
pub fn observe_transition(app: &AppHandle, before: &TimerSnapshot, after: &TimerSnapshot) {
    for event in transition_events(before, after) {
        dispatch(app, event.hook, &event.payload.to_string());
    }
}

/// JSON payload used by start / pause / resume hooks.
fn transition_payload(snapshot: &TimerSnapshot, kind: SegmentKind) -> serde_json::Value {
    serde_json::json!({
        "status": snapshot.status,
        "remainingMs": snapshot.remaining_ms,
        "index": snapshot.index,
        "kind": kind,
        "planTotalMin": snapshot.plan_total_min,
        "snapshot": snapshot,
    })
}

/// JSON payload used by completion hooks: the status/remaining values come from
/// `after`, while `index` and `kind` describe the segment that finished (from
/// `before`).
fn completed_payload(
    before: &TimerSnapshot,
    after: &TimerSnapshot,
    completed_kind: SegmentKind,
) -> serde_json::Value {
    serde_json::json!({
        "status": after.status,
        "remainingMs": after.remaining_ms,
        "index": before.index,
        "kind": completed_kind,
        "planTotalMin": after.plan_total_min,
        "snapshot": after,
    })
}

/// Kind of the segment at `index`, falling back to focus for an empty plan.
fn segment_kind(snapshot: &TimerSnapshot, index: usize) -> SegmentKind {
    snapshot
        .schedule
        .get(index)
        .map_or(SegmentKind::Focus, |segment| segment.kind)
}

/// `focus.completed` for focus blocks, `break.completed` for both break kinds.
fn completed_hook(kind: SegmentKind) -> PluginHook {
    if kind.is_focus() {
        PluginHook::FocusCompleted
    } else {
        PluginHook::BreakCompleted
    }
}

/// `focus.started` for focus blocks, `break.started` for both break kinds.
fn started_hook(kind: SegmentKind) -> PluginHook {
    if kind.is_focus() {
        PluginHook::FocusStarted
    } else {
        PluginHook::BreakStarted
    }
}

#[cfg(test)]
mod tests {
    use super::{
        EnabledPlugin, HeartbeatState, XorShift64, completed_payload, heartbeat_delay_sec,
        iso8601_utc, select_enabled, transition_events, transition_payload,
    };
    use crate::engine::{
        Rhythm, SegmentKind, SegmentState, SegmentView, TimerSnapshot, TimerStatus,
    };
    use crate::plugins::InstalledPlugin;
    use crate::plugins::{
        AmbientConfig, HeartbeatMode, NoiseKind, PluginCode, PluginCodeRuntime, PluginEntry,
        PluginHeartbeat, PluginHook, PluginKind, PluginSetting,
    };
    use crate::settings::AppSettings;
    use serde_json::json;
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    fn snapshot(status: TimerStatus, index: usize, kinds: &[SegmentKind]) -> TimerSnapshot {
        TimerSnapshot {
            status,
            schedule: kinds
                .iter()
                .enumerate()
                .map(|(position, kind)| SegmentView {
                    index: position,
                    kind: *kind,
                    duration_sec: 60,
                    state: SegmentState::Pending,
                })
                .collect(),
            index,
            remaining_ms: 1_500_000,
            duration_ms: 1_500_000,
            progress: 0.25,
            focused_ms: 0,
            plan_total_min: 25,
            effective_rhythm: Rhythm::STANDARD,
        }
    }

    fn hooks(events: &[super::TransitionEvent]) -> Vec<PluginHook> {
        events.iter().map(|event| event.hook).collect()
    }

    #[test]
    fn idle_to_running_starts_the_timer_and_the_focus_segment() {
        let events = transition_events(
            &snapshot(TimerStatus::Idle, 0, &[SegmentKind::Focus]),
            &snapshot(TimerStatus::Running, 0, &[SegmentKind::Focus]),
        );
        assert_eq!(
            hooks(&events),
            [PluginHook::TimerStarted, PluginHook::FocusStarted]
        );
        assert_eq!(events[0].payload["status"], json!("running"));
        assert_eq!(events[0].payload["kind"], json!("focus"));
        assert_eq!(events[0].payload["planTotalMin"], json!(25));
        assert_eq!(
            events[0].payload["snapshot"]["remainingMs"],
            json!(1_500_000)
        );
    }

    #[test]
    fn idle_to_running_starts_a_break_segment() {
        let events = transition_events(
            &snapshot(
                TimerStatus::Idle,
                1,
                &[SegmentKind::Focus, SegmentKind::ShortBreak],
            ),
            &snapshot(
                TimerStatus::Running,
                1,
                &[SegmentKind::Focus, SegmentKind::ShortBreak],
            ),
        );
        assert_eq!(
            hooks(&events),
            [PluginHook::TimerStarted, PluginHook::BreakStarted]
        );
        assert_eq!(events[1].payload["kind"], json!("shortBreak"));
    }

    #[test]
    fn pausing_and_resuming_map_to_their_hooks() {
        let running = snapshot(TimerStatus::Running, 0, &[SegmentKind::Focus]);
        let paused = snapshot(TimerStatus::Paused, 0, &[SegmentKind::Focus]);
        assert_eq!(
            hooks(&transition_events(&running, &paused)),
            [PluginHook::TimerPaused]
        );
        assert_eq!(
            hooks(&transition_events(&paused, &running)),
            [PluginHook::TimerResumed],
            "resuming must not be reported as a fresh start"
        );
    }

    #[test]
    fn a_finished_focus_segment_reports_focus_completed_from_the_before_snapshot() {
        let before = snapshot(
            TimerStatus::Running,
            0,
            &[SegmentKind::Focus, SegmentKind::ShortBreak],
        );
        let mut after = snapshot(
            TimerStatus::SegmentComplete,
            0,
            &[SegmentKind::Focus, SegmentKind::ShortBreak],
        );
        after.remaining_ms = 0;
        let events = transition_events(&before, &after);
        assert_eq!(hooks(&events), [PluginHook::FocusCompleted]);
        assert_eq!(events[0].payload["kind"], json!("focus"));
        assert_eq!(events[0].payload["index"], json!(0));
        assert_eq!(events[0].payload["status"], json!("segmentComplete"));
    }

    #[test]
    fn a_finished_break_segment_reports_break_completed() {
        let before = snapshot(
            TimerStatus::Running,
            1,
            &[SegmentKind::Focus, SegmentKind::LongBreak],
        );
        let after = snapshot(
            TimerStatus::SegmentComplete,
            1,
            &[SegmentKind::Focus, SegmentKind::LongBreak],
        );
        let events = transition_events(&before, &after);
        assert_eq!(hooks(&events), [PluginHook::BreakCompleted]);
        assert_eq!(events[0].payload["kind"], json!("longBreak"));
    }

    #[test]
    fn finishing_the_last_segment_reports_completion_and_session_completed() {
        let before = snapshot(TimerStatus::Running, 0, &[SegmentKind::Focus]);
        let after = snapshot(TimerStatus::SessionComplete, 0, &[SegmentKind::Focus]);
        let events = transition_events(&before, &after);
        assert_eq!(
            hooks(&events),
            [PluginHook::FocusCompleted, PluginHook::SessionCompleted]
        );
        assert_eq!(events[1].payload["status"], json!("sessionComplete"));
        assert_eq!(events[1].payload["kind"], json!("focus"));
    }

    #[test]
    fn auto_advance_starts_the_new_segment() {
        let before = snapshot(
            TimerStatus::SegmentComplete,
            0,
            &[SegmentKind::Focus, SegmentKind::ShortBreak],
        );
        let after = snapshot(
            TimerStatus::Running,
            1,
            &[SegmentKind::Focus, SegmentKind::ShortBreak],
        );
        let events = transition_events(&before, &after);
        assert_eq!(
            hooks(&events),
            [PluginHook::TimerStarted, PluginHook::BreakStarted]
        );
        assert_eq!(events[0].payload["index"], json!(1));
        assert_eq!(events[0].payload["kind"], json!("shortBreak"));
    }

    #[test]
    fn starting_a_new_session_after_completion_starts_the_timer() {
        let before = snapshot(TimerStatus::SessionComplete, 0, &[SegmentKind::Focus]);
        let after = snapshot(TimerStatus::Running, 0, &[SegmentKind::Focus]);
        assert_eq!(
            hooks(&transition_events(&before, &after)),
            [PluginHook::TimerStarted, PluginHook::FocusStarted]
        );
    }

    #[test]
    fn a_completion_and_auto_advance_observed_together_report_both_segments() {
        let before = snapshot(
            TimerStatus::Running,
            0,
            &[SegmentKind::Focus, SegmentKind::ShortBreak],
        );
        let after = snapshot(
            TimerStatus::Running,
            1,
            &[SegmentKind::Focus, SegmentKind::ShortBreak],
        );
        assert_eq!(
            hooks(&transition_events(&before, &after)),
            [
                PluginHook::FocusCompleted,
                PluginHook::TimerStarted,
                PluginHook::BreakStarted
            ]
        );
    }

    #[test]
    fn unchanged_snapshots_produce_no_events() {
        let running = snapshot(TimerStatus::Running, 0, &[SegmentKind::Focus]);
        assert!(transition_events(&running, &running).is_empty());
        let idle = snapshot(TimerStatus::Idle, 0, &[SegmentKind::Focus]);
        assert!(transition_events(&idle, &idle).is_empty());
        // Navigation between idle segments is not a start or a completion.
        let skipped = snapshot(
            TimerStatus::Idle,
            1,
            &[SegmentKind::Focus, SegmentKind::ShortBreak],
        );
        assert!(transition_events(&idle, &skipped).is_empty());
    }

    #[test]
    fn payloads_are_camel_case_and_include_the_shared_fields() {
        let snapshot = snapshot(TimerStatus::Running, 0, &[SegmentKind::Focus]);
        let payload = transition_payload(&snapshot, SegmentKind::Focus);
        for key in [
            "status",
            "remainingMs",
            "index",
            "kind",
            "planTotalMin",
            "snapshot",
        ] {
            assert!(payload.get(key).is_some(), "missing payload field {key}");
        }
        assert_eq!(
            payload["snapshot"]["effectiveRhythm"]["focusMin"],
            json!(25)
        );
        assert_eq!(payload["snapshot"]["status"], json!("running"));

        let before = snapshot.clone();
        let after = snapshot;
        let completed = completed_payload(&before, &after, SegmentKind::ShortBreak);
        assert_eq!(completed["kind"], json!("shortBreak"));
        assert_eq!(completed["index"], json!(0));
    }

    fn heartbeat(mode: HeartbeatMode) -> PluginHeartbeat {
        match mode {
            HeartbeatMode::Periodic => PluginHeartbeat {
                mode,
                interval_sec: 10.0,
                interval_setting: None,
                mean_sec: 0.0,
                stddev_sec: 0.0,
                min_sec: 0.0,
                max_sec: 0.0,
            },
            HeartbeatMode::Normal => PluginHeartbeat {
                mode,
                interval_sec: 0.0,
                interval_setting: None,
                mean_sec: 100.0,
                stddev_sec: 50.0,
                min_sec: 90.0,
                max_sec: 110.0,
            },
        }
    }

    fn enabled_plugin(id: &str, code: PluginCode) -> EnabledPlugin {
        EnabledPlugin {
            id: id.to_string(),
            dir: PathBuf::from("."),
            code,
            heartbeat_interval_override: None,
        }
    }

    fn executable_code(hooks: Vec<PluginHook>, heartbeat: Option<PluginHeartbeat>) -> PluginCode {
        PluginCode {
            runtime: PluginCodeRuntime::Executable,
            entry: "run.py".to_string(),
            interpreter: Some("python".to_string()),
            args: Vec::new(),
            hooks,
            heartbeat,
        }
    }

    #[test]
    fn the_rng_is_deterministic_and_inside_its_range() {
        let mut first = XorShift64::new(42);
        let mut second = XorShift64::new(42);
        for _ in 0..100 {
            let left = first.next_u64();
            assert_eq!(left, second.next_u64(), "the same seed must repeat");
        }
        let mut uniform = XorShift64::new(42);
        for _ in 0..100 {
            assert!((0.0..1.0).contains(&uniform.next_f64()));
        }
        let mut different = XorShift64::new(43);
        assert_ne!(
            XorShift64::new(42).next_u64(),
            different.next_u64(),
            "different seeds must differ"
        );
        assert_eq!(XorShift64::new(0).state, 0x9E37_79B9_7F4A_7C15);
    }

    #[test]
    fn periodic_heartbeats_use_the_fixed_interval() {
        let mut rng = XorShift64::new(7);
        let heartbeat = heartbeat(HeartbeatMode::Periodic);
        for _ in 0..10 {
            assert_eq!(heartbeat_delay_sec(&heartbeat, &mut rng), 10.0);
        }
    }

    #[test]
    fn normal_heartbeats_are_clipped_and_centred_on_the_mean() {
        let mut rng = XorShift64::new(11);
        let heartbeat = heartbeat(HeartbeatMode::Normal);
        let mut sum = 0.0;
        let mut min = f64::MAX;
        let mut max = f64::MIN;
        for _ in 0..2_000 {
            let delay = heartbeat_delay_sec(&heartbeat, &mut rng);
            assert!(
                (90.0..=110.0).contains(&delay),
                "delay {delay} must be clipped into [90, 110]"
            );
            sum += delay;
            min = min.min(delay);
            max = max.max(delay);
        }
        let mean = sum / 2_000.0;
        assert!(
            (mean - 100.0).abs() < 2.0,
            "the sampled mean {mean} should be close to 100"
        );
        assert!(max - min > 1.0, "the distribution should not be constant");
    }

    #[test]
    fn heartbeat_scheduling_fires_only_when_due_and_recomputes_the_next_time() {
        let now = Instant::now();
        let wall_now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let plugin = enabled_plugin(
            "com.example.tick",
            executable_code(
                vec![PluginHook::Heartbeat],
                Some(heartbeat(HeartbeatMode::Periodic)),
            ),
        );
        let enabled = vec![plugin];
        let mut scheduler = HeartbeatState::new(5);
        scheduler.sync(&enabled, now, wall_now);
        assert_eq!(scheduler.len(), 1);

        assert!(
            scheduler
                .take_due(&enabled, now + Duration::from_secs(9), wall_now)
                .is_empty(),
            "the heartbeat is not due before the interval"
        );
        let fires = scheduler.take_due(
            &enabled,
            now + Duration::from_secs(10),
            wall_now + Duration::from_secs(10),
        );
        assert_eq!(fires.len(), 1);
        assert_eq!(fires[0].plugin_id, "com.example.tick");
        assert_eq!(fires[0].interval_sec, 10.0);
        assert_eq!(
            fires[0].due_at,
            wall_now + Duration::from_secs(10),
            "doneAt is the wall-clock instant the heartbeat was due"
        );
        // The next occurrence is relative to the fire instant.
        assert!(
            scheduler
                .take_due(
                    &enabled,
                    now + Duration::from_secs(19),
                    wall_now + Duration::from_secs(19)
                )
                .is_empty()
        );
        assert_eq!(
            scheduler
                .take_due(
                    &enabled,
                    now + Duration::from_secs(20),
                    wall_now + Duration::from_secs(20)
                )
                .len(),
            1
        );
    }

    #[test]
    fn heartbeat_setting_override_is_used_and_reschedules_on_change() {
        let mut plugin = enabled_plugin(
            "example.camera",
            executable_code(
                vec![PluginHook::Heartbeat],
                Some(heartbeat(HeartbeatMode::Periodic)),
            ),
        );
        plugin.heartbeat_interval_override = Some(25.0);

        let mut scheduler = HeartbeatState::new(5);
        let now = Instant::now();
        let wall = SystemTime::now();
        scheduler.sync(std::slice::from_ref(&plugin), now, wall);
        assert_eq!(
            scheduler.next_due("example.camera"),
            Some(now + Duration::from_secs(25))
        );

        // Changing the setting and reloading the runtime reschedules from now.
        plugin.heartbeat_interval_override = Some(45.0);
        let later = now + Duration::from_secs(5);
        scheduler.sync(std::slice::from_ref(&plugin), later, wall);
        assert_eq!(
            scheduler.next_due("example.camera"),
            Some(later + Duration::from_secs(45))
        );
    }

    #[test]
    fn heartbeat_scheduling_ignores_plugins_without_the_hook_or_heartbeat() {
        let now = Instant::now();
        let wall_now = SystemTime::UNIX_EPOCH;
        let enabled = vec![
            enabled_plugin(
                "com.example.no-heartbeat",
                executable_code(vec![PluginHook::Heartbeat], None),
            ),
            enabled_plugin(
                "com.example.no-hook",
                executable_code(
                    vec![PluginHook::TimerStarted],
                    Some(heartbeat(HeartbeatMode::Periodic)),
                ),
            ),
            enabled_plugin(
                "com.example.javascript",
                PluginCode {
                    runtime: PluginCodeRuntime::JavaScript,
                    entry: "main.js".to_string(),
                    interpreter: None,
                    args: Vec::new(),
                    hooks: vec![PluginHook::Heartbeat],
                    heartbeat: Some(heartbeat(HeartbeatMode::Periodic)),
                },
            ),
        ];
        let mut scheduler = HeartbeatState::new(5);
        scheduler.sync(&enabled, now, wall_now);
        assert!(scheduler.is_empty());
    }

    #[test]
    fn heartbeat_scheduling_drops_plugins_that_became_ineligible() {
        let now = Instant::now();
        let wall_now = SystemTime::UNIX_EPOCH;
        let plugin = enabled_plugin(
            "com.example.tick",
            executable_code(
                vec![PluginHook::Heartbeat],
                Some(heartbeat(HeartbeatMode::Periodic)),
            ),
        );
        let mut scheduler = HeartbeatState::new(5);
        scheduler.sync(std::slice::from_ref(&plugin), now, wall_now);
        assert_eq!(scheduler.len(), 1);
        scheduler.sync(&[], now, wall_now);
        assert!(scheduler.is_empty());
        assert!(scheduler.next_due("com.example.tick").is_none());
    }

    #[test]
    fn iso8601_timestamps_are_utc_with_milliseconds() {
        let time = UNIX_EPOCH + Duration::from_secs(1);
        assert_eq!(iso8601_utc(time), "1970-01-01T00:00:01.000Z");
        let timestamp = iso8601_utc(SystemTime::UNIX_EPOCH);
        assert!(timestamp.ends_with('Z'));
    }

    fn plugin_entry(id: &str, code: Option<PluginCode>) -> PluginEntry {
        PluginEntry {
            id: id.to_string(),
            name: "Plugin".to_string(),
            description: None,
            version: "1.0.0".to_string(),
            author: None,
            kind: PluginKind::Ambient,
            ambient: Some(AmbientConfig {
                noise: NoiseKind::White,
                volume: 0.4,
            }),
            dial: None,
            settings: Vec::<PluginSetting>::new(),
            code,
            locales: BTreeMap::new(),
        }
    }

    fn installed(id: &str, code: Option<PluginCode>) -> InstalledPlugin {
        InstalledPlugin {
            dir: PathBuf::from("/plugins").join(id),
            entry: plugin_entry(id, code),
        }
    }

    #[test]
    fn only_enabled_trusted_plugins_with_code_are_selected() {
        let code = executable_code(vec![PluginHook::TimerStarted], None);
        let installed = vec![
            installed("com.example.both", Some(code.clone())),
            installed("com.example.enabled-only", Some(code.clone())),
            installed("com.example.trusted-only", Some(code.clone())),
            installed("com.example.declarative", None),
        ];
        let mut plugins = BTreeMap::new();
        plugins.insert("com.example.both".to_string(), true);
        plugins.insert("com.example.enabled-only".to_string(), true);
        plugins.insert("com.example.trusted-only".to_string(), false);
        let mut trusted = BTreeMap::new();
        trusted.insert("com.example.both".to_string(), true);
        trusted.insert("com.example.enabled-only".to_string(), false);
        trusted.insert("com.example.trusted-only".to_string(), true);
        let settings = AppSettings {
            plugins,
            trusted_plugins: trusted,
            ..AppSettings::default()
        };

        let enabled = select_enabled(&installed, &settings);
        assert_eq!(enabled.len(), 1);
        assert_eq!(enabled[0].id, "com.example.both");
        assert_eq!(enabled[0].dir, PathBuf::from("/plugins/com.example.both"));
        assert_eq!(enabled[0].code, code);
    }
}
