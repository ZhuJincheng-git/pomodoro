/**
 * The IPC contract between the React frontend and the Rust core.
 *
 * These types mirror the `serde` representation of the Rust structs in
 * `src-tauri/src/` one to one (camelCase on the wire). When you change a field
 * here, change it in Rust as well — `docs/ARCHITECTURE.md` describes the
 * mapping and the event flow in detail.
 */

/** Visual themes. Kept in sync with the CSS `data-theme` attribute. */
export type ThemeId = 'sunrise' | 'graphite' | 'midnight';

/** UI languages shipped with the app. */
export type LanguageId = 'zh' | 'en';

/** Built-in focus rhythms; `custom` reads its numbers from `customRhythm`. */
export type RhythmId = 'std' | 'deep' | 'light' | 'custom';

/** One phase of a session. */
export type SegmentKind = 'focus' | 'shortBreak' | 'longBreak';

/**
 * Engine states.
 *
 * - `idle`: a segment is loaded but not started.
 * - `running`: the clock is ticking.
 * - `paused`: the clock is frozen.
 * - `segmentComplete`: the current segment just finished; waiting for the user
 *   or for auto-advance when `autoStartBreaks` / `autoStartFocus` allow it.
 * - `sessionComplete`: every segment of the plan has been completed.
 */
export type TimerStatus = 'idle' | 'running' | 'paused' | 'segmentComplete' | 'sessionComplete';

/** Top level views of the app shell. */
export type ViewId = 'timer' | 'plugins' | 'history' | 'settings';

/** Generic rhythm description: focus/break lengths in minutes. */
export interface Rhythm {
  focusMin: number;
  shortMin: number;
  longMin: number;
  /** A long break replaces the short break every `every` focus blocks. */
  every: number;
}

/** Physical window rectangle used to restore the main window. */
export interface WindowBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Ambient noise providers a plugin may request. */
export type NoiseKind = 'white' | 'pink' | 'brown';

/** A single value a plugin setting can hold. */
export type PluginSettingValue = string | number | boolean;

/** Select option of a plugin setting (`icon` is `null` when not provided). */
export interface PluginSettingOption {
  value: string;
  label: string;
  icon: string | null;
}

/**
 * Image option rendered as a rounded-square tile in a horizontally scrollable
 * strip. `image` is a `data:` URL produced by Rust from a file inside the
 * plugin folder (never a remote URL).
 */
export interface PluginImageOption {
  value: string;
  label: string | null;
  image: string;
}

/**
 * Declarative description of one configurable plugin parameter.
 *
 * Plugins only describe their settings; the shell renders them with the shared
 * controls and persists the values in `AppSettings.pluginSettings`.
 */
export type PluginSetting =
  | {
      key: string;
      type: 'select';
      icon: string;
      options: PluginSettingOption[];
      default: string;
    }
  | {
      key: string;
      type: 'dropdown';
      icon: string;
      options: PluginSettingOption[];
      default: string;
    }
  | {
      key: string;
      type: 'number';
      icon: string;
      min: number;
      max: number;
      step: number;
      default: number;
    }
  | { key: string; type: 'toggle'; icon: string; default: boolean }
  | { key: string; type: 'text'; icon: string; maxLength: number; default: string }
  | { key: string; type: 'color'; icon: string; default: string }
  | {
      key: string;
      type: 'image';
      icon: string;
      options: PluginImageOption[];
      default: string;
    };

// ---------------------------------------------------------------------------
// Executable plugins
// ---------------------------------------------------------------------------

/** Hooks a plugin can subscribe to. */
export type PluginHook =
  | 'app.started'
  | 'timer.started'
  | 'timer.paused'
  | 'timer.resumed'
  | 'focus.started'
  | 'focus.completed'
  | 'break.started'
  | 'break.completed'
  | 'session.completed'
  | 'heartbeat';

/** Heartbeat scheduling: a fixed period or a normal distribution around a mean. */
export interface PluginHeartbeat {
  mode: 'periodic' | 'normal';
  /** Used when `mode` is `periodic`. Clamped to 10s..24h. */
  intervalSec: number;
  /** Optional `number` setting key overriding `intervalSec` (periodic only). */
  intervalSetting: string | null;
  /** Used when `mode` is `normal`. */
  meanSec: number;
  stddevSec: number;
  minSec: number;
  maxSec: number;
}

/**
 * Optional executable part of a plugin.
 *
 * - `javascript`: `entry` is a `.js` file executed in a sandboxed Web Worker
 *   with an explicit `orbit` API (no DOM, no direct Tauri access).
 * - `executable`: Rust spawns `interpreter` (when set) or the entry file itself
 *   with `args`, sending the event payload as JSON on stdin. The process runs
 *   with its working directory inside the plugin folder and is killed after a
 *   timeout.
 */
export interface PluginCode {
  runtime: 'javascript' | 'executable';
  /** Path relative to the plugin folder; no traversal, no absolute paths. */
  entry: string;
  interpreter: string | null;
  args: string[];
  hooks: PluginHook[];
  heartbeat: PluginHeartbeat | null;
}

/** Event payload pushed to executable plugins. */
export interface PluginEventPayload {
  pluginId: string;
  event: PluginHook;
  /** JSON-encoded snapshot/state for the event. */
  payload: string;
}

/** Why the active user-data folder is where it is. */
export type StorageMode = 'default' | 'custom' | 'portable';

/** Active user-data folder shown by the settings page. */
export interface StorageInfo {
  /** Settings, history, plugins and plugin data. */
  dataDir: string;
  /** Folder used by "reset to default" / portable defaults. */
  defaultDir: string;
  /** Folder containing the executable. */
  exeDir: string;
  mode: StorageMode;
}

/** How the shell/native side reminds the user when a segment completes. */
export type ReminderMode = 'system' | 'toast' | 'enhanced';

/** Everything that is persisted between launches. Owned and validated by Rust. */
export interface AppSettings {
  theme: ThemeId;
  language: LanguageId;
  /** Total planned session length in minutes. */
  totalMin: number;
  rhythmId: RhythmId;
  customRhythm: Rhythm;
  autoStartBreaks: boolean;
  autoStartFocus: boolean;
  reminderMode: ReminderMode;
  sound: boolean;
  launchAtLogin: boolean;
  /** Keyboard shortcut overrides keyed by action; missing entries use defaults. */
  shortcuts?: Record<string, string>;
  /** Record completed segments in the history file ("数据统计"). */
  recordStats: boolean;
  /** Enabled state per plugin id. */
  plugins: Record<string, boolean>;
  /** Values chosen in plugin settings dialogs: plugin id → setting key → value. */
  pluginSettings: Record<string, Record<string, PluginSettingValue>>;
  /**
   * Plugin ids whose executable code the user has explicitly allowed. Empty for
   * declarative-only plugins (they never need a warning).
   */
  trustedPlugins: Record<string, boolean>;
  lastView: ViewId;
  /** Ignored by `update_settings`; persisted through `save_window_bounds`. */
  windowBounds: WindowBounds | null;
}

/** A rendered schedule entry. */
export interface SegmentView {
  index: number;
  kind: SegmentKind;
  durationSec: number;
  state: 'done' | 'active' | 'pending';
}

/** Full engine snapshot. Emitted on every state change and returned by every command. */
export interface TimerSnapshot {
  status: TimerStatus;
  schedule: SegmentView[];
  /** Index of the currently loaded segment. */
  index: number;
  remainingMs: number;
  /** Duration of the currently loaded segment in milliseconds. */
  durationMs: number;
  /** 0..1 progress of the current segment. */
  progress: number;
  /** Completed focused milliseconds within the current session plan. */
  focusedMs: number;
  planTotalMin: number;
  effectiveRhythm: Rhythm;
}

/** High frequency payload emitted while the timer is running. */
export interface TickPayload {
  remainingMs: number;
  progress: number;
  /** `true` while the engine is auto-advancing after a completed segment. */
  autoAdvancing: boolean;
}

/** Emitted once when a segment reaches zero. */
export interface SegmentCompletedPayload {
  completedKind: SegmentKind;
  nextKind: SegmentKind | null;
  sessionComplete: boolean;
  snapshot: TimerSnapshot;
}

/** One recorded (completed) segment. */
export interface SessionRecord {
  id: string;
  kind: SegmentKind;
  /** ISO-8601 UTC timestamps. */
  startedAt: string;
  endedAt: string;
  durationSec: number;
  planTotalMin: number;
  rhythmId: RhythmId;
}

// ---------------------------------------------------------------------------
// Plugins
// ---------------------------------------------------------------------------

/** Plugin kinds the shell knows how to apply. */
export type PluginKind = 'ambient' | 'dial' | 'utility';

export interface PluginAmbient {
  noise: NoiseKind;
  /** 0..1 */
  volume: number;
}

/** Palette applied to the timer dial while the plugin is enabled. */
export interface PluginDial {
  progress: string;
  /** JSON key is `break` — a CSS custom property name conflict forces this. */
  break: string;
  track: string;
  ink: string;
  background: string;
}

/** Optional translated labels of one declarative setting. */
export interface PluginLocaleSetting {
  label: string;
  /** Option labels keyed by option value. */
  options?: Record<string, string>;
}

/** Optional translated plugin metadata from a manifest. */
export interface PluginLocale {
  name: string;
  /** `null` falls back to the manifest's top-level description. */
  description: string | null;
  /** Translated setting labels, keyed by setting key. */
  settings?: Record<string, PluginLocaleSetting>;
}

/** A plugin manifest discovered by the Rust core under `<config>/plugins/`. */
export interface PluginEntry {
  id: string;
  name: string;
  description: string | null;
  version: string;
  author: string | null;
  kind: PluginKind;
  ambient: PluginAmbient | null;
  dial: PluginDial | null;
  settings: PluginSetting[];
  /** `null` for declarative-only plugins. */
  code: PluginCode | null;
  /** Translations keyed by app language (`zh` / `en`); optional for older plugins. */
  locales?: Record<string, PluginLocale>;
}

/** Initial state payload returned by the `bootstrap` command. */
export interface BootstrapPayload {
  settings: AppSettings;
  timer: TimerSnapshot;
  sessions: SessionRecord[];
  appVersion: string;
  /** `true` when no settings file existed yet. */
  firstRun: boolean;
}

/** Commands pushed from the tray to the React shell. */
export type UiCommand = 'toggle-mini' | 'show-window';

export interface UiCommandPayload {
  command: UiCommand;
}

/** Event names used across the IPC boundary. */
export const EVENTS = {
  timerSnapshot: 'orbit://timer-snapshot',
  timerTick: 'orbit://timer-tick',
  segmentCompleted: 'orbit://segment-completed',
  settingsChanged: 'orbit://settings-changed',
  uiCommand: 'orbit://ui-command',
  /** Executable-plugin hook emitted by the Rust runtime (JS host + scripts). */
  pluginEvent: 'orbit://plugin-event',
  celebration: 'orbit://celebration',
} as const;

/** Command names used across the IPC boundary. */
export const COMMANDS = {
  bootstrap: 'bootstrap',
  timerSnapshot: 'timer_snapshot',
  timerStart: 'timer_start',
  timerPause: 'timer_pause',
  timerToggle: 'timer_toggle',
  timerReset: 'timer_reset',
  timerNext: 'timer_next',
  timerPrev: 'timer_prev',
  timerSelect: 'timer_select',
  updateSettings: 'update_settings',
  saveWindowBounds: 'save_window_bounds',
  historyList: 'history_list',
  historyClear: 'history_clear',
  exportSessionsCsv: 'export_sessions_csv',
  pluginsList: 'plugins_list',
  openPluginsDir: 'open_plugins_dir',
  /** Source text of a JavaScript plugin entry (size capped by Rust). */
  pluginCode: 'plugin_code',
  pluginStorageGet: 'plugin_storage_get',
  pluginStorageSet: 'plugin_storage_set',
  pluginStorageDelete: 'plugin_storage_delete',
  pluginStorageList: 'plugin_storage_list',
  pluginStorageClear: 'plugin_storage_clear',
  storageInfo: 'storage_info',
  setDataDir: 'set_data_dir',
  resetDataDir: 'reset_data_dir',
  openDataDir: 'open_data_dir',
  restartApp: 'restart_app',
  showCelebration: 'show_celebration',
} as const;
