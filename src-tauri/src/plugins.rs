//! Declarative third-party plugin discovery.
//!
//! A plugin is a folder inside `<app_config_dir>/plugins` that contains exactly
//! one `plugin.json` manifest:
//!
//! ```text
//! <app_config_dir>/plugins/
//! ├── com.example.rain/
//! │   └── plugin.json
//! └── com.example.dial/
//!     └── plugin.json
//! ```
//!
//! # Security model
//!
//! Plugins are **declarative data plus an explicitly declared, user-trusted
//! entry point**. Rust reads no file other than the `plugin.json` manifest of a
//! top-level plugin folder, the declared `code.entry` file and the image files
//! referenced by `image` settings, and it executes nothing until the user has
//! both enabled and explicitly trusted a plugin:
//!
//! - only one level of sub-folders is inspected, deeper folders are ignored;
//! - symbolic links are skipped, so a manifest can never point outside the
//!   plugin folder;
//! - manifests larger than 64 KiB are ignored;
//! - every manifest is validated strictly (id, name, version, kind, colours and
//!   declarative settings); an invalid manifest is skipped with a warning
//!   instead of failing the whole list.
//!
//! The React shell renders and applies the declarative part of a manifest and
//! runs `javascript` entries in a sandboxed Web Worker; the Rust core reports
//! what is installed through [`list_installed`], serves the JavaScript source
//! through [`read_javascript_source`], can reveal the plugin folder through
//! [`open_plugins_dir`] and runs `executable` plugins through
//! [`crate::plugin_runtime`]. Per-plugin state lives in
//! [`crate::plugin_storage`].
//!
//! # Declarative settings
//!
//! A manifest may declare up to 24 configurable settings
//! (the `"settings"` array), each rendered by the shell as an icon-led control:
//! a [`PluginSetting::Select`] / [`PluginSetting::Dropdown`] list, a
//! [`PluginSetting::Number`] stepper, a [`PluginSetting::Toggle`] switch, a
//! [`PluginSetting::Color`] picker, a [`PluginSetting::Text`] field or a
//! [`PluginSetting::Image`] tile strip.
//!
//! Every setting has a `key` and an `icon` shared by all variants; the lower-case
//! `"type"` string selects the variant:
//!
//! | `type`     | own fields                          | wire shape example |
//! | ---------- | ----------------------------------- | ------------------ |
//! | `select`   | `options`, `default`                | `{"key":"noise","type":"select","icon":"waves","options":[{"value":"white","label":"White"}],"default":"white"}` |
//! | `dropdown` | `options`, `default` (same as `select`) | `{"key":"tone","type":"dropdown","icon":"bell","options":[{"value":"soft","label":"Soft"}],"default":"soft"}` |
//! | `number`   | `min`, `max`, `step`, `default`     | `{"key":"volume","type":"number","icon":"volume","min":0,"max":100,"step":5,"default":40}` |
//! | `toggle`   | `default`                           | `{"key":"soft","type":"toggle","icon":"bell","default":true}` |
//! | `color`    | `default`                           | `{"key":"progress","type":"color","icon":"palette","default":"#f05a47"}` |
//! | `text`     | `maxLength`, `default`              | `{"key":"quote","type":"text","icon":"keyboard","maxLength":80,"default":"Focus"}` |
//! | `image`    | `options`, `default`                | `{"key":"dial","type":"image","icon":"grid","options":[{"value":"sun","label":"Sun","image":"data:image/svg+xml;base64,..."}],"default":"sun"}` |
//!
//! The rules a manifest must satisfy:
//!
//! - at most 24 settings, and every `key` is unique;
//! - `key`: `[a-z0-9_-]{1,32}`; `icon`: `[a-z-]{1,32}`. Unknown icon names are
//!   accepted on purpose: the shell maps them to a fallback icon;
//! - `select` / `dropdown`: 2 to 16 `options` with unique `value`s matching
//!   `[a-z0-9._-]{1,32}`, `label`s trimmed to 1 to 24 characters, optional
//!   option `icon`s (same pattern, serialised as `null` when absent) and a
//!   `default` equal to one of the option values;
//! - `number`: finite `min`, `max` and `step` with `min < max` and `step > 0`,
//!   plus a finite `default` inside `[min, max]`;
//! - `toggle`: a boolean `default`;
//! - `color`: a `#rgb`, `#rrggbb` or `#rrggbbaa` `default`, normalised to lower
//!   case (surrounding whitespace is ignored);
//! - `text`: an integer `maxLength` in `1..=200` and a `default` whose character
//!   count does not exceed `maxLength`;
//! - `image`: 1 to 16 options with unique `value`s (same pattern as `select`),
//!   optional `label`s trimmed to 1 to 24 characters (`null` when absent), an
//!   `image` file embedded as a `data:` URL (see [Image settings](#image-settings))
//!   and a `default` equal to one of the option values.
//!
//! Anything else — an unknown `type`, a missing required field, a wrong JSON
//! type, duplicate keys or values, an out-of-range number — invalidates the
//! whole manifest and the plugin is skipped with a warning.
//!
//! Rust owns the schema: it validates the declaration and normalises it into
//! [`PluginEntry::settings`]. It does **not** store or validate the user's
//! chosen values against that schema; the values are persisted verbatim (within
//! generic bounds) in [`crate::settings::AppSettings::plugin_settings`] and are
//! applied by the shell.
//!
//! # Executable plugins
//!
//! A manifest may additionally declare an optional `"code"` block
//! ([`PluginCode`]) that turns the plugin into an **executable** plugin:
//!
//! | `runtime`    | meaning |
//! | ------------ | ------- |
//! | `javascript` | `entry` is a UTF-8 `.js` file executed by the shell in a sandboxed Web Worker; [`PluginCode::interpreter`] must be `null`. |
//! | `executable` | Rust runs `interpreter` (when set) or the entry file itself with `args`, with the working directory inside the plugin folder. |
//!
//! Both runtimes subscribe to one or more [`PluginHook`]s and may declare a
//! [`PluginHeartbeat`] (a fixed period or a normal distribution around a mean).
//! Execution is gated on both `AppSettings::plugins[id] == true` and
//! `AppSettings::trusted_plugins[id] == true`; Rust validates the declaration and
//! the referenced files when the manifest is loaded, and the actual execution is
//! performed by [`crate::plugin_runtime`].
//!
//! The `"code"` block is validated as strictly as every other field:
//!
//! - `entry` is a relative path inside the plugin folder (`/` separators, no
//!   absolute path, no `.` / `..` components, at most 128 characters) that must
//!   resolve to an existing regular file that is not a symbolic link;
//! - a `javascript` entry must end with `.js` (ASCII case-insensitive) and be at
//!   most 256 KiB of readable UTF-8 text;
//! - `interpreter` is optional for `executable` plugins only: 1 to 64 characters
//!   from `[A-Za-z0-9._-]` after trimming (`"python"`, `"pwsh"`, `"node"`, ...);
//! - at most 8 `args`, each at most 128 characters;
//! - 1 to 10 unique `hooks` from the documented list;
//! - `heartbeat` is optional; `periodic` needs a finite `intervalSec` in
//!   `10.0..=86400.0`, `normal` needs finite `meanSec` (10..=86400),
//!   `stddevSec` (0.1..=86400), `minSec` / `maxSec` (5..=86400) with
//!   `minSec <= maxSec` and `meanSec` inside `[minSec, maxSec]`. `periodic` may
//!   also name a `number` setting in `intervalSetting`; its value (10..=86400)
//!   overrides `intervalSec` and is re-read when settings change. All heartbeat
//!   fields are always serialised; fields unused by the selected mode are `0.0`.
//!
//! # Image settings
//!
//! An [`PluginSetting::Image`] option points at a file **inside** the plugin
//! folder (`assets/neon.svg`, at most 128 characters, no absolute paths and no
//! `..` components). Only `png`, `jpg`, `jpeg`, `webp` and `svg` files are
//! accepted, they must be regular files (not symbolic links) of at most 64 KiB,
//! and their content is inlined into the manifest as a `data:<mime>;base64,...`
//! URL — the shell never receives a file path. A missing, oversized,
//! symbolic-link or otherwise invalid image invalidates the whole plugin,
//! exactly like any other invalid field.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

/// Name of the per-plugin manifest file.
const MANIFEST_FILE: &str = "plugin.json";
/// Sub-folder of the app config directory that holds the plugins.
const PLUGINS_DIR_NAME: &str = "plugins";
/// Largest manifest accepted, in bytes (64 KiB).
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
/// Largest number of plugins returned by one scan.
const MAX_PLUGINS: usize = 64;
/// Largest plugin id length, in characters.
const PLUGIN_ID_MAX_CHARS: usize = 64;
/// Largest plugin display name length, in characters after trimming.
const PLUGIN_NAME_MAX_CHARS: usize = 80;
/// Largest optional description length, in characters after trimming.
const PLUGIN_DESCRIPTION_MAX_CHARS: usize = 280;
/// Largest plugin version length, in characters after trimming.
const PLUGIN_VERSION_MAX_CHARS: usize = 32;
/// Largest optional author length, in characters after trimming.
const PLUGIN_AUTHOR_MAX_CHARS: usize = 80;
/// Lowest accepted ambient plugin volume.
const AMBIENT_VOLUME_MIN: f64 = 0.0;
/// Highest accepted ambient plugin volume.
const AMBIENT_VOLUME_MAX: f64 = 1.0;
/// Volume used when an ambient manifest omits `ambient.volume`.
const AMBIENT_VOLUME_DEFAULT: f64 = 0.4;
/// Largest number of declarative settings a manifest may declare.
const MAX_PLUGIN_SETTINGS: usize = 24;
/// Smallest number of choices of a `select` setting.
const SELECT_OPTIONS_MIN: usize = 2;
/// Largest number of choices of a `select` setting.
const SELECT_OPTIONS_MAX: usize = 32;
/// Largest setting key or select option value length, in characters.
const SETTING_KEY_MAX_CHARS: usize = 32;
/// Largest setting (or select option) icon length, in characters.
const SETTING_ICON_MAX_CHARS: usize = 32;
/// Largest select option label length, in characters after trimming.
const SELECT_LABEL_MAX_CHARS: usize = 24;
/// Smallest number of choices of an `image` setting.
const IMAGE_OPTIONS_MIN: usize = 1;
/// Largest number of choices of an `image` setting.
const IMAGE_OPTIONS_MAX: usize = 16;
/// Smallest accepted `maxLength` of a `text` setting, in characters.
const TEXT_MAX_LENGTH_MIN: usize = 1;
/// Largest accepted `maxLength` of a `text` setting, in characters.
const TEXT_MAX_LENGTH_MAX: usize = 200;
/// Largest plugin-relative path (of a code entry or an image) in characters.
const MAX_RELATIVE_PATH_CHARS: usize = 128;
/// Largest JavaScript entry file accepted, in bytes (256 KiB).
const MAX_JAVASCRIPT_BYTES: u64 = 256 * 1024;
/// Largest image file embedded into a manifest, in bytes (64 KiB).
const MAX_IMAGE_BYTES: u64 = 64 * 1024;
/// Largest interpreter name accepted for an executable plugin, in characters.
const INTERPRETER_MAX_CHARS: usize = 64;
/// Largest number of launch arguments of an executable plugin.
const MAX_CODE_ARGS: usize = 8;
/// Largest length of one launch argument, in characters.
const MAX_CODE_ARG_CHARS: usize = 128;
/// Smallest number of hooks an executable plugin may subscribe to.
const MIN_HOOKS: usize = 1;
/// Largest number of hooks an executable plugin may subscribe to.
const MAX_HOOKS: usize = 10;
/// Lower bound of the period of a `periodic` heartbeat, in seconds.
pub(crate) const HEARTBEAT_INTERVAL_MIN_SEC: f64 = 10.0;
/// Upper bound of every heartbeat duration, in seconds (24 hours).
pub(crate) const HEARTBEAT_MAX_SEC: f64 = 86_400.0;
/// Lower bound of the standard deviation of a `normal` heartbeat, in seconds.
const HEARTBEAT_STDDEV_MIN_SEC: f64 = 0.1;
/// Lower bound of the `minSec` / `maxSec` clip of a `normal` heartbeat.
const HEARTBEAT_CLIP_MIN_SEC: f64 = 5.0;

/// The kind of a plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginKind {
    /// A generated background noise (white, pink or brown).
    Ambient,
    /// A colour theme for the timer dial.
    Dial,
    /// An executable-only integration with no declarative effect (for example a
    /// camera snapshot helper). Utility plugins are independent of each other
    /// and of the ambient/dial exclusivity rules.
    Utility,
}

/// Noise colour of an [`PluginKind::Ambient`] plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoiseKind {
    /// White noise: equal energy across the spectrum.
    White,
    /// Pink noise: more energy in the lower frequencies.
    Pink,
    /// Brown noise: deeper still.
    Brown,
}

/// Ambient configuration of an [`PluginKind::Ambient`] plugin.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmbientConfig {
    /// Which noise colour the shell should generate.
    pub noise: NoiseKind,
    /// Playback volume, clamped to `0.0..=1.0`.
    pub volume: f64,
}

/// Dial colour theme of an [`PluginKind::Dial`] plugin.
///
/// All colours are lowercase CSS hex strings (`#rgb`, `#rrggbb` or
/// `#rrggbbaa`), as validated and normalised from the manifest.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DialConfig {
    /// Colour of the focus progress arc.
    pub progress: String,
    /// Colour of the break progress arc (the manifest key is `break`, which is
    /// a reserved word in Rust).
    #[serde(rename = "break")]
    pub break_color: String,
    /// Colour of the idle progress track.
    pub track: String,
    /// Colour of the timer text.
    pub ink: String,
    /// Colour behind the dial.
    pub background: String,
}

/// One choice of a [`PluginSetting::Select`] setting.
///
/// This is the wire shape of `{ value, label, icon? }`; the optional `icon` is
/// always serialised and is `null` when the manifest omits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSettingOption {
    /// Machine value persisted for this choice.
    pub value: String,
    /// Human readable label, trimmed and 1 to 24 characters long.
    pub label: String,
    /// Optional icon name, `[a-z-]{1,32}`; `None` serialises as `null`.
    pub icon: Option<String>,
}

/// One image choice of a [`PluginSetting::Image`] setting.
///
/// This is the wire shape of `{ value, label?, image }`; the optional `label` is
/// always serialised and is `null` when the manifest omits it. `image` is a
/// `data:<mime>;base64,...` URL produced by Rust from a file inside the plugin
/// folder — the shell never receives a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginImageOption {
    /// Machine value persisted for this choice.
    pub value: String,
    /// Optional human readable label, trimmed and 1 to 24 characters long;
    /// `None` serialises as `null`.
    pub label: Option<String>,
    /// Embedded image as a `data:` URL.
    pub image: String,
}

/// One declarative setting offered by a plugin.
///
/// This is the exact wire shape of `PluginSetting` in `src/types/contract.ts`:
/// every variant carries the common `key` and `icon` plus its own fields, and
/// the discriminant is the lower-case `type` string. Settings are validated
/// from the manifest before they reach the shell; the shell renders them and
/// persists the chosen values in
/// [`crate::settings::AppSettings::plugin_settings`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum PluginSetting {
    /// A closed list of choices, rendered as a dropdown.
    Select {
        /// Stable setting key, `[a-z0-9_-]{1,32}`.
        key: String,
        /// Icon name, `[a-z-]{1,32}`.
        icon: String,
        /// 2 to 16 unique choices.
        options: Vec<PluginSettingOption>,
        /// One of the option values.
        default: String,
    },
    /// A closed list of choices, rendered as a compact dropdown.
    ///
    /// Validated exactly like [`PluginSetting::Select`]; the wire discriminant
    /// is `dropdown`.
    Dropdown {
        /// Stable setting key, `[a-z0-9_-]{1,32}`.
        key: String,
        /// Icon name, `[a-z-]{1,32}`.
        icon: String,
        /// 2 to 16 unique choices.
        options: Vec<PluginSettingOption>,
        /// One of the option values.
        default: String,
    },
    /// A bounded numeric value, rendered as a slider or stepper.
    Number {
        /// Stable setting key, `[a-z0-9_-]{1,32}`.
        key: String,
        /// Icon name, `[a-z-]{1,32}`.
        icon: String,
        /// Inclusive lower bound.
        min: f64,
        /// Inclusive upper bound, strictly greater than `min`.
        max: f64,
        /// Strictly positive increment.
        step: f64,
        /// Finite value inside `[min, max]`.
        default: f64,
    },
    /// A boolean switch.
    Toggle {
        /// Stable setting key, `[a-z0-9_-]{1,32}`.
        key: String,
        /// Icon name, `[a-z-]{1,32}`.
        icon: String,
        /// Initial state.
        default: bool,
    },
    /// A CSS hex colour, rendered as a colour picker.
    Color {
        /// Stable setting key, `[a-z0-9_-]{1,32}`.
        key: String,
        /// Icon name, `[a-z-]{1,32}`.
        icon: String,
        /// Lowercase `#rgb`, `#rrggbb` or `#rrggbbaa` colour.
        default: String,
    },
    /// A single line of free text.
    Text {
        /// Stable setting key, `[a-z0-9_-]{1,32}`.
        key: String,
        /// Icon name, `[a-z-]{1,32}`.
        icon: String,
        /// Maximum number of characters the shell accepts, `1..=200`.
        max_length: usize,
        /// Initial text; its character count must not exceed `maxLength`.
        default: String,
    },
    /// A closed list of embedded images, rendered as a tile strip.
    Image {
        /// Stable setting key, `[a-z0-9_-]{1,32}`.
        key: String,
        /// Icon name, `[a-z-]{1,32}`.
        icon: String,
        /// 1 to 16 unique choices with an embedded image each.
        options: Vec<PluginImageOption>,
        /// One of the option values.
        default: String,
    },
}

impl PluginSetting {
    /// The unique key of this setting within its plugin.
    pub fn key(&self) -> &str {
        match self {
            Self::Select { key, .. }
            | Self::Dropdown { key, .. }
            | Self::Number { key, .. }
            | Self::Toggle { key, .. }
            | Self::Color { key, .. }
            | Self::Text { key, .. }
            | Self::Image { key, .. } => key,
        }
    }
}

/// Execution runtime of an optional `"code"` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginCodeRuntime {
    /// The entry is JavaScript executed by the shell in a sandboxed Web Worker.
    JavaScript,
    /// Rust spawns the entry (or its interpreter) as an operating system
    /// process.
    Executable,
}

/// One event a plugin's executable code can subscribe to.
///
/// The wire representation is the dotted lower-case name (for example
/// `"timer.started"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PluginHook {
    /// The application finished starting up.
    #[serde(rename = "app.started")]
    AppStarted,
    /// A segment started from idle (or the timer resumed after a reset).
    #[serde(rename = "timer.started")]
    TimerStarted,
    /// A running timer was paused.
    #[serde(rename = "timer.paused")]
    TimerPaused,
    /// A paused timer was resumed.
    #[serde(rename = "timer.resumed")]
    TimerResumed,
    /// A focus segment started.
    #[serde(rename = "focus.started")]
    FocusStarted,
    /// A focus segment finished.
    #[serde(rename = "focus.completed")]
    FocusCompleted,
    /// A break segment started.
    #[serde(rename = "break.started")]
    BreakStarted,
    /// A break segment finished.
    #[serde(rename = "break.completed")]
    BreakCompleted,
    /// The last segment of the session plan finished.
    #[serde(rename = "session.completed")]
    SessionCompleted,
    /// A scheduled heartbeat fired.
    #[serde(rename = "heartbeat")]
    Heartbeat,
}

impl PluginHook {
    /// Wire representation used by the IPC contract.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AppStarted => "app.started",
            Self::TimerStarted => "timer.started",
            Self::TimerPaused => "timer.paused",
            Self::TimerResumed => "timer.resumed",
            Self::FocusStarted => "focus.started",
            Self::FocusCompleted => "focus.completed",
            Self::BreakStarted => "break.started",
            Self::BreakCompleted => "break.completed",
            Self::SessionCompleted => "session.completed",
            Self::Heartbeat => "heartbeat",
        }
    }
}

/// How a plugin heartbeat is scheduled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HeartbeatMode {
    /// A fixed period of [`PluginHeartbeat::interval_sec`].
    Periodic,
    /// A random period drawn from a normal distribution and clipped.
    Normal,
}

/// Heartbeat schedule of an executable plugin.
///
/// Every field is always serialised; the ones unused by [`PluginHeartbeat::mode`]
/// are `0.0`. See the [module documentation](self) for the validation rules.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginHeartbeat {
    /// Scheduling mode.
    pub mode: HeartbeatMode,
    /// Fixed period in seconds (`periodic` only).
    pub interval_sec: f64,
    /// Optional plugin setting key that overrides [`interval_sec`](Self::interval_sec)
    /// for `periodic` heartbeats; the referenced setting must be a `number`.
    pub interval_setting: Option<String>,
    /// Mean period in seconds (`normal` only).
    pub mean_sec: f64,
    /// Standard deviation in seconds (`normal` only).
    pub stddev_sec: f64,
    /// Smallest allowed period in seconds (`normal` only).
    pub min_sec: f64,
    /// Largest allowed period in seconds (`normal` only).
    pub max_sec: f64,
}

/// Optional executable part of a plugin.
///
/// See the [module documentation](self) for the validation rules. The wire shape
/// is `PluginCode` in `src/types/contract.ts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginCode {
    /// How the entry is executed.
    pub runtime: PluginCodeRuntime,
    /// Entry file, relative to the plugin folder.
    pub entry: String,
    /// Interpreter used to run the entry; `null` for `javascript`.
    pub interpreter: Option<String>,
    /// Fixed arguments passed to an executable plugin.
    pub args: Vec<String>,
    /// Events the plugin wants to receive, in manifest order.
    pub hooks: Vec<PluginHook>,
    /// Optional heartbeat schedule.
    pub heartbeat: Option<PluginHeartbeat>,
}

/// One installed plugin together with the folder it was discovered in.
///
/// The wire `PluginEntry` deliberately carries no path; the folder is only kept
/// in memory for the runtime that has to spawn executable entries.
#[derive(Debug, Clone, PartialEq)]
pub struct InstalledPlugin {
    /// Absolute path of the plugin folder.
    pub dir: PathBuf,
    /// Validated manifest.
    pub entry: PluginEntry,
}

/// One installed plugin, as reported to the React shell.
///
/// This is the exact wire shape of `PluginEntry` in `src/types/contract.ts`:
/// `description` and `author` are `null` when the manifest omits them, exactly
/// one of `ambient` / `dial` is non-`null` matching [`PluginEntry::kind`],
/// `settings` is always an array (empty when the manifest declares none) and
/// `code` is `null` for declarative-only plugins.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginEntry {
    /// Unique plugin id, `[a-z0-9._-]{1,64}`.
    pub id: String,
    /// Human readable plugin name.
    pub name: String,
    /// Optional description, at most 280 characters.
    pub description: Option<String>,
    /// Plugin version string, `1..=32` characters.
    pub version: String,
    /// Optional author name, at most 80 characters.
    pub author: Option<String>,
    /// What the plugin configures.
    pub kind: PluginKind,
    /// Ambient configuration; `Some` exactly when [`PluginEntry::kind`] is
    /// [`PluginKind::Ambient`].
    pub ambient: Option<AmbientConfig>,
    /// Dial theme; `Some` exactly when [`PluginEntry::kind`] is
    /// [`PluginKind::Dial`].
    pub dial: Option<DialConfig>,
    /// Declarative settings offered by the plugin, in manifest order.
    ///
    /// Empty when the manifest has no `"settings"` array. Values chosen by the
    /// user are not part of the entry; they live in
    /// [`crate::settings::AppSettings::plugin_settings`].
    pub settings: Vec<PluginSetting>,
    /// Optional executable part; `null` for declarative-only plugins.
    pub code: Option<PluginCode>,
    /// Optional translated names/descriptions keyed by app language (`zh` / `en`).
    pub locales: BTreeMap<String, PluginLocale>,
}

/// One translated plugin view used when the app language matches its key.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginLocale {
    /// Translated plugin name.
    pub name: String,
    /// Translated description; `null` falls back to the manifest default.
    pub description: Option<String>,
    /// Optional translated labels and option labels keyed by setting key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, PluginSettingLocale>,
}

/// Localized labels for one declarative setting.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSettingLocale {
    /// Translated setting label.
    pub label: String,
    /// Translated option labels keyed by option value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
}

/// The raw manifest document, validated into a [`PluginEntry`] by
/// [`RawManifest::validate`].
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawManifest {
    id: String,
    name: String,
    #[serde(default)]
    description: Option<String>,
    version: String,
    #[serde(default)]
    author: Option<String>,
    kind: PluginKind,
    #[serde(default)]
    ambient: Option<RawAmbientConfig>,
    #[serde(default)]
    dial: Option<RawDialConfig>,
    #[serde(default)]
    settings: Vec<RawPluginSetting>,
    #[serde(default)]
    code: Option<RawPluginCode>,
    #[serde(default)]
    locales: BTreeMap<String, RawPluginLocale>,
}

/// Untrusted translation block of a manifest.
#[derive(Debug, Deserialize)]
struct RawPluginLocale {
    name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    settings: BTreeMap<String, RawPluginSettingLocale>,
}

/// Untrusted translated labels of one setting.
#[derive(Debug, Deserialize)]
struct RawPluginSettingLocale {
    label: String,
    #[serde(default)]
    options: BTreeMap<String, String>,
}

/// Untrusted ambient block of a manifest.
#[derive(Debug, Deserialize)]
struct RawAmbientConfig {
    noise: NoiseKind,
    #[serde(default)]
    volume: Option<f64>,
}

/// Untrusted dial block of a manifest.
#[derive(Debug, Deserialize)]
struct RawDialConfig {
    progress: String,
    #[serde(rename = "break")]
    break_color: String,
    track: String,
    ink: String,
    background: String,
}

/// Untrusted declaration of one plugin setting.
///
/// The `type` discriminant is lower case and selects the variant; every other
/// field is typed here so serde rejects missing fields and wrong JSON types
/// before [`RawPluginSetting::validate`] applies the semantic rules.
#[derive(Debug, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
enum RawPluginSetting {
    /// A closed list of choices, rendered as a dropdown.
    Select {
        key: String,
        icon: String,
        options: Vec<RawSelectOption>,
        default: String,
    },
    /// A closed list of choices, rendered as a compact dropdown.
    Dropdown {
        key: String,
        icon: String,
        options: Vec<RawSelectOption>,
        default: String,
    },
    /// A bounded numeric value, rendered as a slider or stepper.
    Number {
        key: String,
        icon: String,
        min: f64,
        max: f64,
        step: f64,
        default: f64,
    },
    /// A boolean switch.
    Toggle {
        key: String,
        icon: String,
        default: bool,
    },
    /// A CSS hex colour, rendered as a colour picker.
    Color {
        key: String,
        icon: String,
        default: String,
    },
    /// A single line of free text.
    Text {
        key: String,
        icon: String,
        max_length: usize,
        default: String,
    },
    /// A closed list of embedded images.
    Image {
        key: String,
        icon: String,
        options: Vec<RawImageOption>,
        default: String,
    },
}

/// Untrusted choice of a select setting.
#[derive(Debug, Deserialize)]
struct RawSelectOption {
    value: String,
    label: String,
    #[serde(default)]
    icon: Option<String>,
}

/// Untrusted choice of an image setting.
#[derive(Debug, Deserialize)]
struct RawImageOption {
    value: String,
    #[serde(default)]
    label: Option<String>,
    image: String,
}

/// Untrusted `"code"` block of a manifest.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPluginCode {
    runtime: PluginCodeRuntime,
    entry: String,
    #[serde(default)]
    interpreter: Option<String>,
    #[serde(default)]
    args: Vec<String>,
    hooks: Vec<PluginHook>,
    #[serde(default)]
    heartbeat: Option<RawPluginHeartbeat>,
}

/// Untrusted `"heartbeat"` block of a `"code"` block.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPluginHeartbeat {
    mode: HeartbeatMode,
    #[serde(default)]
    interval_sec: Option<f64>,
    #[serde(default)]
    interval_setting: Option<String>,
    #[serde(default)]
    mean_sec: Option<f64>,
    #[serde(default)]
    stddev_sec: Option<f64>,
    #[serde(default)]
    min_sec: Option<f64>,
    #[serde(default)]
    max_sec: Option<f64>,
}

/// Validates the optional translations and returns the wire DTO.
///
/// Only languages shipped by the app are accepted. A manifest may provide just
/// one translation; the top-level name/description remains the fallback.
fn validate_locales(
    locales: BTreeMap<String, RawPluginLocale>,
    settings: &[PluginSetting],
) -> Result<BTreeMap<String, PluginLocale>, String> {
    if locales.len() > 2 {
        return Err("\"locales\" must contain at most 2 languages".to_string());
    }
    let mut validated = BTreeMap::new();
    for (language, raw) in locales {
        if !matches!(language.as_str(), "zh" | "en") {
            return Err(format!(
                "unsupported locale {language:?}; expected \"zh\" or \"en\""
            ));
        }
        let name = required_text(
            &raw.name,
            &format!("locales.{language}.name"),
            PLUGIN_NAME_MAX_CHARS,
        )?;
        let description = optional_text(
            raw.description.as_deref(),
            &format!("locales.{language}.description"),
            PLUGIN_DESCRIPTION_MAX_CHARS,
        )?;
        let mut localized_settings = BTreeMap::new();
        for (key, raw_setting) in raw.settings {
            let setting = settings
                .iter()
                .find(|setting| setting.key() == key)
                .ok_or_else(|| {
                    format!("locales.{language}.settings references unknown setting {key:?}")
                })?;
            let label = required_text(
                &raw_setting.label,
                &format!("locales.{language}.settings.{key}.label"),
                48,
            )?;
            let option_values: Vec<&str> = match setting {
                PluginSetting::Select { options, .. } | PluginSetting::Dropdown { options, .. } => {
                    options.iter().map(|option| option.value.as_str()).collect()
                }
                PluginSetting::Image { options, .. } => {
                    options.iter().map(|option| option.value.as_str()).collect()
                }
                PluginSetting::Number { .. }
                | PluginSetting::Toggle { .. }
                | PluginSetting::Color { .. }
                | PluginSetting::Text { .. } => Vec::new(),
            };
            if !raw_setting.options.is_empty() && option_values.is_empty() {
                return Err(format!(
                    "locales.{language}.settings.{key} has options but the setting has no options"
                ));
            }
            let mut options = BTreeMap::new();
            for (value, option_label) in raw_setting.options {
                if !option_values.contains(&value.as_str()) {
                    return Err(format!(
                        "locales.{language}.settings.{key} references unknown option {value:?}"
                    ));
                }
                let option_label = required_text(
                    &option_label,
                    &format!("locales.{language}.settings.{key}.options.{value}"),
                    24,
                )?;
                options.insert(value, option_label);
            }
            localized_settings.insert(key, PluginSettingLocale { label, options });
        }
        validated.insert(
            language,
            PluginLocale {
                name,
                description,
                settings: localized_settings,
            },
        );
    }
    Ok(validated)
}

impl RawManifest {
    /// Validates the manifest and turns it into the wire DTO.
    ///
    /// `plugin_dir` is the folder the manifest lives in; it is needed to check
    /// that the declared code entry and the embedded setting images really exist
    /// inside the plugin folder.
    fn validate(self, plugin_dir: &Path) -> Result<PluginEntry, String> {
        if !is_valid_plugin_id(&self.id) {
            return Err(format!(
                "invalid plugin id {:?}: expected 1..={PLUGIN_ID_MAX_CHARS} characters from [a-z0-9._-]",
                self.id
            ));
        }
        let name = required_text(&self.name, "name", PLUGIN_NAME_MAX_CHARS)?;
        let description = optional_text(
            self.description.as_deref(),
            "description",
            PLUGIN_DESCRIPTION_MAX_CHARS,
        )?;
        let version = required_text(&self.version, "version", PLUGIN_VERSION_MAX_CHARS)?;
        let author = optional_text(self.author.as_deref(), "author", PLUGIN_AUTHOR_MAX_CHARS)?;
        let settings = validate_plugin_settings(self.settings, plugin_dir)?;
        let locales = validate_locales(self.locales, &settings)?;
        let code = match self.code {
            Some(code) => Some(code.validate(plugin_dir)?),
            None => None,
        };
        if let Some(setting_key) = code
            .as_ref()
            .and_then(|code| code.heartbeat.as_ref())
            .and_then(|heartbeat| heartbeat.interval_setting.as_deref())
        {
            match settings.iter().find(|setting| setting.key() == setting_key) {
                Some(PluginSetting::Number { .. }) => {}
                Some(_) => {
                    return Err(format!(
                        "heartbeat intervalSetting {setting_key:?} must reference a number setting"
                    ));
                }
                None => {
                    return Err(format!(
                        "heartbeat intervalSetting {setting_key:?} is not declared in settings"
                    ));
                }
            }
        }

        let (ambient, dial) = match self.kind {
            PluginKind::Ambient => {
                let raw = self
                    .ambient
                    .ok_or_else(|| "kind \"ambient\" requires an \"ambient\" object".to_string())?;
                let volume = sanitize_volume(raw.volume.unwrap_or(AMBIENT_VOLUME_DEFAULT));
                (
                    Some(AmbientConfig {
                        noise: raw.noise,
                        volume,
                    }),
                    None,
                )
            }
            PluginKind::Utility => {
                if self.ambient.is_some() {
                    return Err(
                        "kind \"utility\" must not define an \"ambient\" object".to_string()
                    );
                }
                if self.dial.is_some() {
                    return Err("kind \"utility\" must not define a \"dial\" object".to_string());
                }
                if code.is_none() {
                    return Err("kind \"utility\" requires executable plugin code".to_string());
                }
                (None, None)
            }
            PluginKind::Dial => {
                let raw = self
                    .dial
                    .ok_or_else(|| "kind \"dial\" requires a \"dial\" object".to_string())?;
                let dial = DialConfig {
                    progress: normalize_hex_color("progress", &raw.progress)?,
                    break_color: normalize_hex_color("break", &raw.break_color)?,
                    track: normalize_hex_color("track", &raw.track)?,
                    ink: normalize_hex_color("ink", &raw.ink)?,
                    background: normalize_hex_color("background", &raw.background)?,
                };
                (None, Some(dial))
            }
        };

        Ok(PluginEntry {
            id: self.id,
            name,
            description,
            version,
            author,
            kind: self.kind,
            ambient,
            dial,
            settings,
            code,
            locales,
        })
    }
}

impl RawPluginCode {
    /// Validates the `"code"` block and checks the referenced file.
    fn validate(self, plugin_dir: &Path) -> Result<PluginCode, String> {
        let entry = validate_relative_path("code.entry", &self.entry, MAX_RELATIVE_PATH_CHARS)
            .map_err(|reason| format!("invalid code entry: {reason}"))?;
        let entry_path = checked_plugin_file(plugin_dir, &entry)
            .map_err(|reason| format!("invalid code entry: {reason}"))?;

        let interpreter = match (self.runtime, self.interpreter) {
            (PluginCodeRuntime::JavaScript, Some(_)) => {
                return Err(
                    "a javascript plugin must declare \"interpreter\": null or omit it".to_string(),
                );
            }
            (PluginCodeRuntime::JavaScript, None) => None,
            (PluginCodeRuntime::Executable, Some(raw)) => Some(
                validate_interpreter(&raw)
                    .map_err(|reason| format!("invalid \"code.interpreter\": {reason}"))?,
            ),
            (PluginCodeRuntime::Executable, None) => None,
        };

        if self.args.len() > MAX_CODE_ARGS {
            return Err(format!(
                "\"code.args\" must have at most {MAX_CODE_ARGS} entries, got {}",
                self.args.len()
            ));
        }
        for (index, argument) in self.args.iter().enumerate() {
            if argument.chars().count() > MAX_CODE_ARG_CHARS {
                return Err(format!(
                    "\"code.args\" entry {index} must be at most {MAX_CODE_ARG_CHARS} characters"
                ));
            }
        }

        if !(MIN_HOOKS..=MAX_HOOKS).contains(&self.hooks.len()) {
            return Err(format!(
                "\"code.hooks\" must list {MIN_HOOKS}..={MAX_HOOKS} hooks, got {}",
                self.hooks.len()
            ));
        }
        if self.hooks.iter().collect::<BTreeSet<_>>().len() != self.hooks.len() {
            return Err("\"code.hooks\" must not contain duplicate hooks".to_string());
        }

        let heartbeat = match self.heartbeat {
            Some(raw) => Some(raw.validate()?),
            None => None,
        };

        if self.runtime == PluginCodeRuntime::JavaScript {
            if !entry.to_ascii_lowercase().ends_with(".js") {
                return Err(format!(
                    "a javascript entry must be a .js file, got {entry:?}"
                ));
            }
            validate_javascript_file(&entry_path, &entry)?;
        }

        Ok(PluginCode {
            runtime: self.runtime,
            entry,
            interpreter,
            args: self.args,
            hooks: self.hooks,
            heartbeat,
        })
    }
}

impl RawPluginHeartbeat {
    /// Validates the heartbeat declaration and normalises it for the wire.
    ///
    /// Fields that the selected [mode](HeartbeatMode) does not use are always
    /// serialised as `0.0`.
    fn validate(self) -> Result<PluginHeartbeat, String> {
        match self.mode {
            HeartbeatMode::Periodic => {
                let interval_sec = required_heartbeat_seconds("intervalSec", self.interval_sec)?;
                if !(HEARTBEAT_INTERVAL_MIN_SEC..=HEARTBEAT_MAX_SEC).contains(&interval_sec) {
                    return Err(format!(
                        "heartbeat intervalSec must be in {HEARTBEAT_INTERVAL_MIN_SEC}..={HEARTBEAT_MAX_SEC}, got {interval_sec}"
                    ));
                }
                let interval_setting = match self.interval_setting {
                    Some(key) => {
                        if !is_valid_setting_key(&key) {
                            return Err(format!(
                                "heartbeat intervalSetting is not a valid setting key: {key:?}"
                            ));
                        }
                        Some(key)
                    }
                    None => None,
                };
                Ok(PluginHeartbeat {
                    mode: HeartbeatMode::Periodic,
                    interval_sec,
                    interval_setting,
                    mean_sec: 0.0,
                    stddev_sec: 0.0,
                    min_sec: 0.0,
                    max_sec: 0.0,
                })
            }
            HeartbeatMode::Normal => {
                if self.interval_setting.is_some() {
                    return Err(
                        "heartbeat intervalSetting is only supported for periodic heartbeats"
                            .to_string(),
                    );
                }
                let mean_sec = required_heartbeat_seconds("meanSec", self.mean_sec)?;
                let stddev_sec = required_heartbeat_seconds("stddevSec", self.stddev_sec)?;
                let min_sec = required_heartbeat_seconds("minSec", self.min_sec)?;
                let max_sec = required_heartbeat_seconds("maxSec", self.max_sec)?;
                if !(HEARTBEAT_INTERVAL_MIN_SEC..=HEARTBEAT_MAX_SEC).contains(&mean_sec) {
                    return Err(format!(
                        "heartbeat meanSec must be in {HEARTBEAT_INTERVAL_MIN_SEC}..={HEARTBEAT_MAX_SEC}, got {mean_sec}"
                    ));
                }
                if !(HEARTBEAT_STDDEV_MIN_SEC..=HEARTBEAT_MAX_SEC).contains(&stddev_sec) {
                    return Err(format!(
                        "heartbeat stddevSec must be in {HEARTBEAT_STDDEV_MIN_SEC}..={HEARTBEAT_MAX_SEC}, got {stddev_sec}"
                    ));
                }
                for (field, value) in [("minSec", min_sec), ("maxSec", max_sec)] {
                    if !(HEARTBEAT_CLIP_MIN_SEC..=HEARTBEAT_MAX_SEC).contains(&value) {
                        return Err(format!(
                            "heartbeat {field} must be in {HEARTBEAT_CLIP_MIN_SEC}..={HEARTBEAT_MAX_SEC}, got {value}"
                        ));
                    }
                }
                if min_sec > max_sec {
                    return Err(format!(
                        "heartbeat minSec ({min_sec}) must not exceed maxSec ({max_sec})"
                    ));
                }
                if mean_sec < min_sec || mean_sec > max_sec {
                    return Err(format!(
                        "heartbeat meanSec ({mean_sec}) must be inside [{min_sec}, {max_sec}]"
                    ));
                }
                Ok(PluginHeartbeat {
                    mode: HeartbeatMode::Normal,
                    interval_sec: 0.0,
                    interval_setting: None,
                    mean_sec,
                    stddev_sec,
                    min_sec,
                    max_sec,
                })
            }
        }
    }
}

/// Reads one required heartbeat duration and rejects non-finite values.
fn required_heartbeat_seconds(field: &str, value: Option<f64>) -> Result<f64, String> {
    let value = value.ok_or_else(|| format!("heartbeat is missing \"{field}\""))?;
    if !value.is_finite() {
        return Err(format!("heartbeat \"{field}\" must be a finite number"));
    }
    Ok(value)
}

impl RawPluginSetting {
    /// Validates one declaration and turns it into the wire DTO.
    ///
    /// Every rule is described on [the module documentation](self); the error
    /// string is logged as part of the manifest warning. `plugin_dir` is needed
    /// to read the image files of an `image` setting.
    fn validate(self, plugin_dir: &Path) -> Result<PluginSetting, String> {
        match self {
            Self::Select {
                key,
                icon,
                options,
                default,
            } => {
                let (options, default) =
                    validate_choice_options(&key, &icon, options, default, "select")?;
                Ok(PluginSetting::Select {
                    key,
                    icon,
                    options,
                    default,
                })
            }
            Self::Dropdown {
                key,
                icon,
                options,
                default,
            } => {
                let (options, default) =
                    validate_choice_options(&key, &icon, options, default, "dropdown")?;
                Ok(PluginSetting::Dropdown {
                    key,
                    icon,
                    options,
                    default,
                })
            }
            Self::Number {
                key,
                icon,
                min,
                max,
                step,
                default,
            } => {
                validate_setting_anchor(&key, &icon)?;
                if !min.is_finite() || !max.is_finite() || !step.is_finite() {
                    return Err(format!(
                        "setting {key:?}: \"min\", \"max\" and \"step\" must be finite numbers"
                    ));
                }
                if min >= max {
                    return Err(format!(
                        "setting {key:?}: \"min\" must be smaller than \"max\""
                    ));
                }
                if step <= 0.0 {
                    return Err(format!(
                        "setting {key:?}: \"step\" must be greater than zero"
                    ));
                }
                if !default.is_finite() {
                    return Err(format!("setting {key:?}: default must be a finite number"));
                }
                if default < min || default > max {
                    return Err(format!(
                        "setting {key:?}: default {default} is outside [{min}, {max}]"
                    ));
                }
                Ok(PluginSetting::Number {
                    key,
                    icon,
                    min,
                    max,
                    step,
                    default,
                })
            }
            Self::Toggle { key, icon, default } => {
                validate_setting_anchor(&key, &icon)?;
                Ok(PluginSetting::Toggle { key, icon, default })
            }
            Self::Color { key, icon, default } => {
                validate_setting_anchor(&key, &icon)?;
                let default = normalize_hex_color_value(&default).map_err(|reason| {
                    format!("setting {key:?}: invalid default colour: {reason}")
                })?;
                Ok(PluginSetting::Color { key, icon, default })
            }
            Self::Text {
                key,
                icon,
                max_length,
                default,
            } => {
                validate_setting_anchor(&key, &icon)?;
                if !(TEXT_MAX_LENGTH_MIN..=TEXT_MAX_LENGTH_MAX).contains(&max_length) {
                    return Err(format!(
                        "setting {key:?}: \"maxLength\" must be in {TEXT_MAX_LENGTH_MIN}..={TEXT_MAX_LENGTH_MAX}, got {max_length}"
                    ));
                }
                let default_chars = default.chars().count();
                if default_chars > max_length {
                    return Err(format!(
                        "setting {key:?}: the default text is {default_chars} characters, more than maxLength ({max_length})"
                    ));
                }
                Ok(PluginSetting::Text {
                    key,
                    icon,
                    max_length,
                    default,
                })
            }
            Self::Image {
                key,
                icon,
                options,
                default,
            } => {
                validate_setting_anchor(&key, &icon)?;
                if !(IMAGE_OPTIONS_MIN..=IMAGE_OPTIONS_MAX).contains(&options.len()) {
                    return Err(format!(
                        "setting {key:?}: an image setting needs {IMAGE_OPTIONS_MIN}..={IMAGE_OPTIONS_MAX} options, got {}",
                        options.len()
                    ));
                }
                let mut choices = Vec::with_capacity(options.len());
                let mut values = BTreeSet::new();
                for (index, option) in options.into_iter().enumerate() {
                    if !is_valid_setting_option_value(&option.value) {
                        return Err(format!(
                            "setting {key:?}: option {index} has an invalid value {:?}, expected 1..={SETTING_KEY_MAX_CHARS} characters from [a-z0-9._-]",
                            option.value
                        ));
                    }
                    if !values.insert(option.value.clone()) {
                        return Err(format!(
                            "setting {key:?}: duplicate option value {:?}",
                            option.value
                        ));
                    }
                    let label = match option.label {
                        Some(raw) => {
                            let trimmed = raw.trim();
                            let label_chars = trimmed.chars().count();
                            if label_chars == 0 || label_chars > SELECT_LABEL_MAX_CHARS {
                                return Err(format!(
                                    "setting {key:?}: option {index} label must be 1..={SELECT_LABEL_MAX_CHARS} characters after trimming"
                                ));
                            }
                            Some(trimmed.to_string())
                        }
                        None => None,
                    };
                    let image =
                        read_image_data_url(plugin_dir, &option.image).map_err(|reason| {
                            format!("setting {key:?}: option {index} image: {reason}")
                        })?;
                    choices.push(PluginImageOption {
                        value: option.value,
                        label,
                        image,
                    });
                }
                if !values.contains(&default) {
                    return Err(format!(
                        "setting {key:?}: default {default:?} is not one of the option values"
                    ));
                }
                Ok(PluginSetting::Image {
                    key,
                    icon,
                    options: choices,
                    default,
                })
            }
        }
    }
}

/// Validates the `options` / `default` pair shared by a `select` and a
/// `dropdown` setting.
fn validate_choice_options(
    key: &str,
    icon: &str,
    options: Vec<RawSelectOption>,
    default: String,
    setting_type: &str,
) -> Result<(Vec<PluginSettingOption>, String), String> {
    validate_setting_anchor(key, icon)?;
    if !(SELECT_OPTIONS_MIN..=SELECT_OPTIONS_MAX).contains(&options.len()) {
        return Err(format!(
            "setting {key:?}: a {setting_type} setting needs {SELECT_OPTIONS_MIN}..={SELECT_OPTIONS_MAX} options, got {}",
            options.len()
        ));
    }
    let mut choices = Vec::with_capacity(options.len());
    let mut values = BTreeSet::new();
    for (index, option) in options.into_iter().enumerate() {
        if !is_valid_setting_option_value(&option.value) {
            return Err(format!(
                "setting {key:?}: option {index} has an invalid value {:?}, expected 1..={SETTING_KEY_MAX_CHARS} characters from [a-z0-9._-]",
                option.value
            ));
        }
        if !values.insert(option.value.clone()) {
            return Err(format!(
                "setting {key:?}: duplicate option value {:?}",
                option.value
            ));
        }
        let label = option.label.trim();
        let label_chars = label.chars().count();
        if label_chars == 0 || label_chars > SELECT_LABEL_MAX_CHARS {
            return Err(format!(
                "setting {key:?}: option {index} label must be 1..={SELECT_LABEL_MAX_CHARS} characters after trimming"
            ));
        }
        let option_icon = match option.icon {
            Some(option_icon) => {
                validate_setting_icon(&option_icon)
                    .map_err(|reason| format!("setting {key:?}: invalid option icon: {reason}"))?;
                Some(option_icon)
            }
            None => None,
        };
        choices.push(PluginSettingOption {
            value: option.value,
            label: label.to_string(),
            icon: option_icon,
        });
    }
    if !values.contains(&default) {
        return Err(format!(
            "setting {key:?}: default {default:?} is not one of the option values"
        ));
    }
    Ok((choices, default))
}

/// Validates the whole `"settings"` array of a manifest.
///
/// Enforces the per-manifest entry limit and unique keys, then validates every
/// declaration with [`RawPluginSetting::validate`].
fn validate_plugin_settings(
    raw: Vec<RawPluginSetting>,
    plugin_dir: &Path,
) -> Result<Vec<PluginSetting>, String> {
    if raw.len() > MAX_PLUGIN_SETTINGS {
        return Err(format!(
            "a manifest may declare at most {MAX_PLUGIN_SETTINGS} settings, got {}",
            raw.len()
        ));
    }
    let mut keys = BTreeSet::new();
    let mut settings = Vec::with_capacity(raw.len());
    for setting in raw {
        let setting = setting.validate(plugin_dir)?;
        if !keys.insert(setting.key().to_string()) {
            return Err(format!(
                "duplicate setting key {:?}: every setting key must be unique",
                setting.key()
            ));
        }
        settings.push(setting);
    }
    Ok(settings)
}

/// Validates the `key` and `icon` shared by every setting variant.
fn validate_setting_anchor(key: &str, icon: &str) -> Result<(), String> {
    if !is_valid_setting_key(key) {
        return Err(format!(
            "invalid setting key {key:?}: expected 1..={SETTING_KEY_MAX_CHARS} characters from [a-z0-9_-]"
        ));
    }
    validate_setting_icon(icon)
}

/// Validates a plugin-relative path such as a code entry or an image.
///
/// Paths must be non-empty after trimming, at most `max_chars` characters, use
/// `/` separators only (no `\`, no drive prefix) and contain no absolute, empty,
/// `.` or `..` components. The trimmed path is returned.
fn validate_relative_path(field: &str, raw: &str, max_chars: usize) -> Result<String, String> {
    let path = raw.trim();
    let characters = path.chars().count();
    if characters == 0 || characters > max_chars {
        return Err(format!(
            "\"{field}\" must be 1..={max_chars} characters after trimming"
        ));
    }
    if path.contains('\\') || path.contains(':') {
        return Err(format!(
            "\"{field}\" must be a relative path using '/' separators and no drive prefix"
        ));
    }
    if path.starts_with('/') {
        return Err(format!("\"{field}\" must not be an absolute path"));
    }
    for component in path.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return Err(format!(
                "\"{field}\" must not contain empty, \".\" or \"..\" path components"
            ));
        }
    }
    Ok(path.to_string())
}

/// Resolves `relative` inside `plugin_dir`, rejecting symbolic links on the way.
///
/// Returns the absolute path of the final component. Every component of the
/// relative path is inspected with [`fs::symlink_metadata`] so that a symlinked
/// folder or file can never redirect a read outside the plugin folder.
fn checked_plugin_file(plugin_dir: &Path, relative: &str) -> Result<PathBuf, String> {
    let components: Vec<&str> = relative.split('/').collect();
    let mut current = plugin_dir.to_path_buf();
    for (index, component) in components.iter().enumerate() {
        current.push(component);
        let metadata = fs::symlink_metadata(&current)
            .map_err(|error| format!("failed to inspect {relative:?}: {error}"))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("{relative:?} is a symbolic link and is not read"));
        }
        if index + 1 == components.len() {
            if !metadata.is_file() {
                return Err(format!("{relative:?} is not a regular file"));
            }
        } else if !metadata.is_dir() {
            return Err(format!(
                "{relative:?} is not a directory (component {component:?})"
            ));
        }
    }
    Ok(current)
}

/// Reads and validates a JavaScript code entry: UTF-8, `.js` and size-bounded.
fn validate_javascript_file(path: &Path, relative: &str) -> Result<(), String> {
    let metadata = fs::metadata(path)
        .map_err(|error| format!("failed to inspect the javascript entry: {error}"))?;
    if metadata.len() > MAX_JAVASCRIPT_BYTES {
        return Err(format!(
            "the javascript entry {relative:?} is {} bytes, more than the {MAX_JAVASCRIPT_BYTES} byte limit",
            metadata.len()
        ));
    }
    let bytes = fs::read(path)
        .map_err(|error| format!("failed to read the javascript entry {relative:?}: {error}"))?;
    if bytes.len() as u64 > MAX_JAVASCRIPT_BYTES {
        return Err(format!(
            "the javascript entry {relative:?} grew beyond the {MAX_JAVASCRIPT_BYTES} byte limit while being read"
        ));
    }
    if std::str::from_utf8(&bytes).is_err() {
        return Err(format!(
            "the javascript entry {relative:?} is not valid UTF-8 text"
        ));
    }
    Ok(())
}

/// Validates an executable plugin interpreter name: `[A-Za-z0-9._-]{1,64}`.
fn validate_interpreter(raw: &str) -> Result<String, String> {
    let interpreter = raw.trim();
    let characters = interpreter.chars().count();
    let valid = (1..=INTERPRETER_MAX_CHARS).contains(&characters)
        && interpreter.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        });
    if valid {
        Ok(interpreter.to_string())
    } else {
        Err(format!(
            "expected 1..={INTERPRETER_MAX_CHARS} characters from [A-Za-z0-9._-], got {raw:?}"
        ))
    }
}

/// Reads an image referenced by an `image` setting and turns it into a `data:`
/// URL.
///
/// `relative` is validated first: it must be a safe relative path inside the
/// plugin folder with a supported extension. The file has to be a regular,
/// non-symlinked file of at most [`MAX_IMAGE_BYTES`] bytes.
fn read_image_data_url(plugin_dir: &Path, relative: &str) -> Result<String, String> {
    let relative = validate_relative_path("image", relative, MAX_RELATIVE_PATH_CHARS)?;
    let mime = image_mime(&relative)?;
    let path = checked_plugin_file(plugin_dir, &relative)?;
    let metadata =
        fs::metadata(&path).map_err(|error| format!("failed to inspect {relative:?}: {error}"))?;
    if metadata.len() > MAX_IMAGE_BYTES {
        return Err(format!(
            "{relative:?} is {} bytes, more than the {MAX_IMAGE_BYTES} byte image limit",
            metadata.len()
        ));
    }
    let bytes = fs::read(&path).map_err(|error| format!("failed to read {relative:?}: {error}"))?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err(format!(
            "{relative:?} grew beyond the {MAX_IMAGE_BYTES} byte image limit while being read"
        ));
    }
    Ok(format!("data:{mime};base64,{}", base64_encode(&bytes)))
}

/// Maps the extension of an image path to its MIME type.
fn image_mime(relative: &str) -> Result<&'static str, String> {
    let extension = Path::new(relative)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("png") => Ok("image/png"),
        Some("jpg" | "jpeg") => Ok("image/jpeg"),
        Some("webp") => Ok("image/webp"),
        Some("svg") => Ok("image/svg+xml"),
        _ => Err(format!(
            "{relative:?} must have one of the extensions png, jpg, jpeg, webp or svg"
        )),
    }
}

/// Base64-encodes `bytes` (standard alphabet, `=` padding).
fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = u32::from(chunk[0]);
        let second = chunk.get(1).copied().map_or(0, u32::from);
        let third = chunk.get(2).copied().map_or(0, u32::from);
        let bits = (first << 16) | (second << 8) | third;
        encoded.push(char::from(ALPHABET[(bits >> 18) as usize & 0x3F]));
        encoded.push(char::from(ALPHABET[(bits >> 12) as usize & 0x3F]));
        if chunk.len() > 1 {
            encoded.push(char::from(ALPHABET[(bits >> 6) as usize & 0x3F]));
        } else {
            encoded.push('=');
        }
        if chunk.len() > 2 {
            encoded.push(char::from(ALPHABET[bits as usize & 0x3F]));
        } else {
            encoded.push('=');
        }
    }
    encoded
}

/// `true` when `key` is a valid plugin setting key: 1 to 32 characters from
/// `[a-z0-9_-]`.
///
/// The same rule is applied to the keys stored in
/// [`crate::settings::AppSettings::plugin_settings`].
pub fn is_valid_setting_key(key: &str) -> bool {
    let characters = key.chars().count();
    (1..=SETTING_KEY_MAX_CHARS).contains(&characters)
        && key.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '_' | '-')
        })
}

/// `true` when `value` is a valid select option value: 1 to 32 characters from
/// `[a-z0-9._-]`.
fn is_valid_setting_option_value(value: &str) -> bool {
    let characters = value.chars().count();
    (1..=SETTING_KEY_MAX_CHARS).contains(&characters)
        && value.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '_' | '-' | '.')
        })
}

/// Validates a setting (or select option) icon name, `[a-z-]{1,32}`.
///
/// Unknown names are allowed on purpose: the shell maps them to a fallback
/// icon, so adding icons later does not need a Rust release.
fn validate_setting_icon(icon: &str) -> Result<(), String> {
    let characters = icon.chars().count();
    let valid = (1..=SETTING_ICON_MAX_CHARS).contains(&characters)
        && icon
            .chars()
            .all(|character| character.is_ascii_lowercase() || character == '-');
    if valid {
        Ok(())
    } else {
        Err(format!(
            "invalid setting icon {icon:?}: expected 1..={SETTING_ICON_MAX_CHARS} characters from [a-z-]"
        ))
    }
}

/// `true` when `id` is a valid plugin id: 1 to 64 characters drawn from
/// `[a-z0-9._-]`.
pub fn is_valid_plugin_id(id: &str) -> bool {
    let characters = id.chars().count();
    (1..=PLUGIN_ID_MAX_CHARS).contains(&characters)
        && id.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '.' | '_' | '-')
        })
}

/// Resolves the plugin directory and makes sure it exists.
///
/// The directory is `<app_config_dir>/plugins`; it is created on first use so
/// the shell can always point the user at it.
///
/// # Errors
///
/// Returns a human readable message when the app config directory cannot be
/// resolved or the plugin folder cannot be created.
pub fn plugins_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = crate::storage_location::data_root(app)?;
    let directory = data_dir.join(PLUGINS_DIR_NAME);
    fs::create_dir_all(&directory)
        .map_err(|error| format!("failed to create {}: {error}", directory.display()))?;
    Ok(directory)
}

/// Lists the installed plugins, sorted by id.
///
/// Only `<plugin folder>/plugin.json` is read (plus the files a valid manifest
/// references); invalid, missing, oversized and nested manifests are skipped with
/// a log line and never fail the list. See the [module documentation](self) for
/// the security model.
///
/// # Errors
///
/// Returns a human readable message when the plugin directory cannot be
/// resolved, created or read.
pub fn list_installed(app: &AppHandle) -> Result<Vec<PluginEntry>, String> {
    Ok(scan_installed(app)?
        .into_iter()
        .map(|plugin| plugin.entry)
        .collect())
}

/// Scans the installed plugins, keeping the folder of every manifest.
///
/// The order and validation rules are the same as [`list_installed`]; the folder
/// is required internally to spawn executable entries and to read the JavaScript
/// entry source. It is never part of the wire `PluginEntry`.
///
/// # Errors
///
/// Returns a human readable message when the plugin directory cannot be
/// resolved, created or read.
pub fn scan_installed(app: &AppHandle) -> Result<Vec<InstalledPlugin>, String> {
    let directory = plugins_dir(app)?;
    scan_plugins(&directory)
}

/// Reads the source of a JavaScript plugin entry.
///
/// `id` must name an installed plugin whose manifest declares
/// `"code": { "runtime": "javascript", ... }`; declarative plugins and
/// executable (non-JavaScript) plugins are rejected with a clear error. The file
/// is re-validated (relative path, regular file, 256 KiB size limit) and returned
/// as UTF-8 text.
///
/// # Errors
///
/// Returns a human readable message when the plugin is not installed, has no
/// JavaScript code or its entry cannot be read.
pub fn read_javascript_source(app: &AppHandle, id: &str) -> Result<String, String> {
    let installed = scan_installed(app)?;
    javascript_source(&installed, id)
}

/// [`read_javascript_source`] over an already scanned plugin list.
fn javascript_source(installed: &[InstalledPlugin], id: &str) -> Result<String, String> {
    let plugin = installed
        .iter()
        .find(|plugin| plugin.entry.id == id)
        .ok_or_else(|| format!("plugin {id:?} is not installed"))?;
    let code = plugin
        .entry
        .code
        .as_ref()
        .ok_or_else(|| format!("plugin {id:?} is declarative and has no executable code"))?;
    if code.runtime != PluginCodeRuntime::JavaScript {
        return Err(format!(
            "plugin {id:?} uses the {:?} runtime and has no JavaScript source",
            code.runtime
        ));
    }
    let path = checked_plugin_file(&plugin.dir, &code.entry)
        .map_err(|reason| format!("the {} entry is invalid: {reason}", code.entry))?;
    validate_javascript_file(&path, &code.entry)
        .map_err(|reason| format!("cannot load plugin {id:?}: {reason}"))?;
    fs::read_to_string(&path)
        .map_err(|error| format!("failed to read the source of plugin {id:?}: {error}"))
}

/// Opens the plugin folder in the operating system's file manager without
/// waiting for it.
///
/// # Errors
///
/// Returns a human readable message when the plugin folder cannot be created or
/// the file manager cannot be spawned.
pub fn open_plugins_dir(app: &AppHandle) -> Result<(), String> {
    let directory = plugins_dir(app)?;
    launch_file_manager(&directory)
        .map_err(|error| format!("failed to open {}: {error}", directory.display()))
}

/// Spawns the file manager for `directory`. The child is not waited on: the
/// file manager outlives Orbit and its exit status is irrelevant.
#[cfg(target_os = "windows")]
fn launch_file_manager(directory: &Path) -> io::Result<()> {
    std::process::Command::new("explorer")
        .arg(directory)
        .spawn()
        .map(|_child| ())
}

/// Spawns the file manager for `directory`. The child is not waited on.
#[cfg(target_os = "macos")]
fn launch_file_manager(directory: &Path) -> io::Result<()> {
    std::process::Command::new("open")
        .arg(directory)
        .spawn()
        .map(|_child| ())
}

/// Spawns the file manager for `directory`. The child is not waited on.
#[cfg(all(unix, not(target_os = "macos")))]
fn launch_file_manager(directory: &Path) -> io::Result<()> {
    std::process::Command::new("xdg-open")
        .arg(directory)
        .spawn()
        .map(|_child| ())
}

/// Platform without a known file manager command.
#[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
fn launch_file_manager(_directory: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "opening a folder is not supported on this platform",
    ))
}

/// Scans `directory` for plugins: one level of sub-folders, each optionally
/// containing a `plugin.json` manifest.
///
/// The scan creates `directory` when it is missing, skips symbolic links and
/// invalid manifests (with a warning), sorts the result by id and caps it at
/// [`MAX_PLUGINS`] entries.
///
/// # Errors
///
/// Returns a human readable message when the directory itself cannot be created
/// or read.
fn scan_plugins(directory: &Path) -> Result<Vec<InstalledPlugin>, String> {
    fs::create_dir_all(directory)
        .map_err(|error| format!("failed to create {}: {error}", directory.display()))?;
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("failed to read {}: {error}", directory.display()))?;

    let mut plugins = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                log::warn!(
                    "failed to read an entry of {}: {error}",
                    directory.display()
                );
                continue;
            }
        };
        match entry.file_type() {
            // Only real folders are plugin candidates; symbolic links are
            // skipped so a plugin cannot point outside the plugins directory.
            Ok(file_type) if file_type.is_dir() => {}
            Ok(_) => continue,
            Err(error) => {
                log::warn!("failed to inspect {}: {error}", entry.path().display());
                continue;
            }
        }

        let plugin_dir = entry.path();
        let manifest_path = plugin_dir.join(MANIFEST_FILE);
        match read_manifest(&manifest_path, &plugin_dir) {
            Ok(Some(plugin)) => plugins.push(InstalledPlugin {
                dir: plugin_dir,
                entry: plugin,
            }),
            Ok(None) => {}
            Err(error) => {
                log::warn!(
                    "skipping the plugin manifest {}: {error}",
                    manifest_path.display()
                );
            }
        }
    }

    plugins.sort_by(|left, right| left.entry.id.cmp(&right.entry.id));
    if plugins.len() > MAX_PLUGINS {
        log::warn!(
            "found {} plugins; keeping the first {MAX_PLUGINS} in id order",
            plugins.len()
        );
        plugins.truncate(MAX_PLUGINS);
    }
    Ok(plugins)
}

/// Reads and validates one manifest.
///
/// Returns `Ok(None)` when there is no manifest file, and an error for a
/// manifest that exists but cannot be used. The file is opened only after a
/// symlink check so a manifest cannot be redirected outside its plugin folder.
/// `plugin_dir` is the folder of the manifest and is used to validate the files
/// referenced by the manifest.
fn read_manifest(path: &Path, plugin_dir: &Path) -> Result<Option<PluginEntry>, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("failed to inspect the manifest: {error}")),
    };
    if metadata.file_type().is_symlink() {
        return Err("the manifest is a symbolic link and is not read".to_string());
    }
    if !metadata.is_file() {
        return Ok(None);
    }
    if metadata.len() > MAX_MANIFEST_BYTES {
        return Err(format!(
            "the manifest is {} bytes, more than the {MAX_MANIFEST_BYTES} byte limit",
            metadata.len()
        ));
    }
    let bytes = fs::read(path).map_err(|error| format!("failed to read the manifest: {error}"))?;
    parse_manifest(&bytes, plugin_dir).map(Some)
}

/// Parses and validates one `plugin.json` document.
fn parse_manifest(bytes: &[u8], plugin_dir: &Path) -> Result<PluginEntry, String> {
    // Tolerate a UTF-8 BOM: manifests are often edited with Windows editors that
    // prepend one.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let manifest: RawManifest =
        serde_json::from_slice(bytes).map_err(|error| format!("invalid manifest JSON: {error}"))?;
    manifest.validate(plugin_dir)
}

/// Validates a required text field and returns it trimmed.
fn required_text(value: &str, field: &str, max_chars: usize) -> Result<String, String> {
    let value = value.trim();
    let characters = value.chars().count();
    if characters == 0 || characters > max_chars {
        return Err(format!(
            "\"{field}\" must be 1..={max_chars} characters after trimming"
        ));
    }
    Ok(value.to_string())
}

/// Validates an optional text field and returns it trimmed; whitespace-only
/// values count as absent.
fn optional_text(
    value: Option<&str>,
    field: &str,
    max_chars: usize,
) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > max_chars {
        return Err(format!(
            "\"{field}\" must be at most {max_chars} characters"
        ));
    }
    Ok(Some(value.to_string()))
}

/// Clamps an ambient volume into the allowed range and replaces non-finite
/// values with the default.
fn sanitize_volume(volume: f64) -> f64 {
    if volume.is_finite() {
        volume.clamp(AMBIENT_VOLUME_MIN, AMBIENT_VOLUME_MAX)
    } else {
        AMBIENT_VOLUME_DEFAULT
    }
}

/// Validates a CSS hex colour (`#rgb`, `#rrggbb` or `#rrggbbaa`) and returns it
/// with surrounding whitespace removed and the digits lowercased.
fn normalize_hex_color_value(value: &str) -> Result<String, String> {
    let value = value.trim();
    let digits = value
        .strip_prefix('#')
        .ok_or_else(|| format!("expected a colour starting with '#': {value:?}"))?;
    if !matches!(digits.len(), 3 | 6 | 8) || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("expected #rgb, #rrggbb or #rrggbbaa: {value:?}"));
    }
    Ok(format!("#{}", digits.to_ascii_lowercase()))
}

/// Validates a dial colour field and returns it normalised.
fn normalize_hex_color(field: &str, value: &str) -> Result<String, String> {
    normalize_hex_color_value(value).map_err(|reason| format!("dial colour \"{field}\": {reason}"))
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_IMAGE_BYTES, MAX_JAVASCRIPT_BYTES, MAX_MANIFEST_BYTES, MAX_PLUGIN_SETTINGS,
        MAX_PLUGINS, PluginCodeRuntime, PluginEntry, PluginHeartbeat, PluginHook, PluginKind,
        PluginSetting, PluginSettingOption, RawPluginSetting, base64_encode, is_valid_plugin_id,
        is_valid_setting_key, javascript_source, normalize_hex_color, parse_manifest, scan_plugins,
    };
    use crate::store::TempDir;
    use serde_json::{Value, json};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn ambient_manifest() -> Value {
        json!({
            "id": "com.example.rain",
            "name": "Rain noise",
            "description": "Soft rain",
            "version": "1.0.0",
            "author": "Example",
            "kind": "ambient",
            "ambient": { "noise": "pink", "volume": 0.4 }
        })
    }

    fn dial_manifest() -> Value {
        json!({
            "id": "com.example.dial",
            "name": "Sunset dial",
            "version": "2.1.0",
            "kind": "dial",
            "dial": {
                "progress": "#F05A47",
                "break": "#4E8FD9",
                "track": "#D5D1C8",
                "ink": "#202421",
                "background": "#F4F1EA"
            }
        })
    }

    fn parse_value(value: &Value) -> Result<PluginEntry, String> {
        parse_value_in(Path::new("."), value)
    }

    fn parse_value_in(plugin_dir: &Path, value: &Value) -> Result<PluginEntry, String> {
        let bytes = serde_json::to_vec(value).expect("the test manifest should serialise");
        parse_manifest(&bytes, plugin_dir)
    }

    fn assert_rejected(value: &Value, expected: &str) {
        let error = parse_value(value).expect_err("the manifest should be rejected");
        assert!(
            error.contains(expected),
            "expected an error containing {expected:?}, got {error:?}"
        );
    }

    fn assert_rejected_in(plugin_dir: &Path, value: &Value, expected: &str) {
        let error = parse_value_in(plugin_dir, value).expect_err("the manifest should be rejected");
        assert!(
            error.contains(expected),
            "expected an error containing {expected:?}, got {error:?}"
        );
    }

    /// Parses a manifest whose `settings` array is `settings`.
    fn parse_settings(settings: Value) -> Result<Vec<PluginSetting>, String> {
        let mut manifest = ambient_manifest();
        manifest["settings"] = settings;
        parse_value(&manifest).map(|entry| entry.settings)
    }

    fn assert_settings_rejected(settings: Value, expected: &str) {
        let error = parse_settings(settings).expect_err("the settings array should be rejected");
        assert!(
            error.contains(expected),
            "expected an error containing {expected:?}, got {error:?}"
        );
    }

    fn assert_settings_accepted(settings: Value) -> Vec<PluginSetting> {
        parse_settings(settings).expect("the settings array should be accepted")
    }

    fn select_setting(options: Value, default: Value) -> Value {
        json!({
            "key": "noise",
            "type": "select",
            "icon": "waves",
            "options": options,
            "default": default
        })
    }

    fn valid_select_options() -> Value {
        json!([
            { "value": "white", "label": "White" },
            { "value": "pink", "label": "Pink", "icon": "waves" }
        ])
    }

    fn all_setting_variants() -> Value {
        json!([
            {
                "key": "noise",
                "type": "select",
                "icon": "waves",
                "options": [
                    { "value": "white", "label": "White" },
                    { "value": "pink", "label": "Pink", "icon": "waves" }
                ],
                "default": "white"
            },
            {
                "key": "volume",
                "type": "number",
                "icon": "volume",
                "min": 0,
                "max": 100,
                "step": 5,
                "default": 40
            },
            { "key": "soft", "type": "toggle", "icon": "bell", "default": true },
            {
                "key": "progress",
                "type": "color",
                "icon": "palette",
                "default": "#F05A47"
            }
        ])
    }

    fn plugin_folder(directory: &Path, folder: &str) -> PathBuf {
        let path = directory.join(folder);
        fs::create_dir_all(&path).expect("the plugin folder should be created");
        path
    }

    fn write_manifest(directory: &Path, folder: &str, contents: &str) {
        let path = plugin_folder(directory, folder);
        fs::write(path.join("plugin.json"), contents).expect("the manifest should be writable");
    }

    /// Parses a manifest whose `settings` array is `settings`, resolving images
    /// against `plugin_dir`.
    fn parse_settings_in(plugin_dir: &Path, settings: Value) -> Result<Vec<PluginSetting>, String> {
        let mut manifest = ambient_manifest();
        manifest["settings"] = settings;
        parse_value_in(plugin_dir, &manifest).map(|entry| entry.settings)
    }

    fn assert_settings_rejected_in(plugin_dir: &Path, settings: Value, expected: &str) {
        let error = parse_settings_in(plugin_dir, settings)
            .expect_err("the settings array should be rejected");
        assert!(
            error.contains(expected),
            "expected an error containing {expected:?}, got {error:?}"
        );
    }

    fn assert_settings_accepted_in(plugin_dir: &Path, settings: Value) -> Vec<PluginSetting> {
        parse_settings_in(plugin_dir, settings).expect("the settings array should be accepted")
    }

    fn code_manifest(state: Value) -> Value {
        let mut manifest = ambient_manifest();
        manifest["code"] = state;
        manifest
    }

    fn write_plugin_file(folder: &Path, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = folder.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the fixture parent should be created");
        }
        fs::write(&path, bytes).expect("the fixture file should be writable");
        path
    }

    #[test]
    fn ambient_manifest_matches_the_contract_shape() {
        let entry = parse_value(&ambient_manifest()).expect("a valid ambient manifest parses");
        assert_eq!(entry.id, "com.example.rain");
        assert_eq!(entry.name, "Rain noise");
        assert_eq!(entry.description.as_deref(), Some("Soft rain"));
        assert_eq!(entry.version, "1.0.0");
        assert_eq!(entry.author.as_deref(), Some("Example"));
        assert_eq!(entry.kind, PluginKind::Ambient);
        assert_eq!(entry.dial, None);
        let ambient = entry.ambient.as_ref().expect("ambient config is present");
        assert_eq!(ambient.noise, super::NoiseKind::Pink);
        assert!((ambient.volume - 0.4).abs() < f64::EPSILON);

        let value = serde_json::to_value(&entry).expect("the entry should serialise");
        assert_eq!(value["kind"], json!("ambient"));
        assert_eq!(value["ambient"], json!({ "noise": "pink", "volume": 0.4 }));
        assert_eq!(value["dial"], Value::Null);
        assert_eq!(value["description"], json!("Soft rain"));
        assert_eq!(value["author"], json!("Example"));
        assert_eq!(value["code"], Value::Null);
        assert_eq!(
            value.as_object().map(|object| object.len()),
            Some(11),
            "the DTO must expose exactly the contract fields"
        );
        assert_eq!(value["settings"], json!([]));
        assert_eq!(value["locales"], json!({}));
    }

    #[test]
    fn optional_text_fields_serialise_as_null() {
        let mut manifest = ambient_manifest();
        manifest.as_object_mut().unwrap().remove("description");
        manifest.as_object_mut().unwrap().remove("author");
        let value =
            serde_json::to_value(parse_value(&manifest).expect("the manifest should parse"))
                .expect("the entry should serialise");
        assert_eq!(value["description"], Value::Null);
        assert_eq!(value["author"], Value::Null);
    }

    fn utility_manifest(state: Value) -> Value {
        json!({
            "id": "com.example.camera",
            "name": "Camera snapshot",
            "description": "Saves a webcam photo about once a minute",
            "version": "1.0.0",
            "author": "Example",
            "kind": "utility",
            "code": state
        })
    }

    #[test]
    fn utility_manifest_requires_code_and_has_no_ambient_or_dial() {
        let directory = TempDir::new("plugins-kind-utility");
        let plugin = plugin_folder(directory.path(), "camera");
        write_plugin_file(&plugin, "main.py", b"print('snapshot')\n");

        let manifest = utility_manifest(json!({
            "runtime": "executable",
            "entry": "main.py",
            "interpreter": "python",
            "args": ["-u"],
            "hooks": ["heartbeat"],
            "heartbeat": {
                "mode": "normal",
                "meanSec": 60,
                "stddevSec": 2.5,
                "minSec": 55,
                "maxSec": 65
            }
        }));
        let entry = parse_value_in(&plugin, &manifest).expect("a utility manifest parses");
        assert_eq!(entry.kind, PluginKind::Utility);
        assert_eq!(entry.ambient, None);
        assert_eq!(entry.dial, None);
        assert!(entry.code.is_some());
        let value = serde_json::to_value(&entry).expect("the entry should serialise");
        assert_eq!(value["kind"], json!("utility"));

        // Utility plugins must ship code: there would be nothing to execute.
        let mut missing_code = manifest.clone();
        missing_code.as_object_mut().unwrap().remove("code");
        assert_rejected_in(&plugin, &missing_code, "requires executable plugin code");

        // Declarative blocks are only valid on their own kinds.
        let mut with_ambient = manifest.clone();
        with_ambient["ambient"] = json!({ "noise": "white", "volume": 0.2 });
        assert_rejected_in(
            &plugin,
            &with_ambient,
            "must not define an \"ambient\" object",
        );
        let mut with_dial = manifest;
        with_dial["dial"] = json!({
            "progress": "#F05A47",
            "break": "#4E8FD9",
            "track": "#D5D1C8",
            "ink": "#202421",
            "background": "#F4F1EA"
        });
        assert_rejected_in(&plugin, &with_dial, "must not define a \"dial\" object");
    }

    #[test]
    fn dial_manifest_normalises_the_colours() {
        let entry = parse_value(&dial_manifest()).expect("a valid dial manifest parses");
        assert_eq!(entry.kind, PluginKind::Dial);
        assert_eq!(entry.ambient, None);
        let dial = entry.dial.as_ref().expect("dial config is present");
        assert_eq!(dial.progress, "#f05a47");
        assert_eq!(dial.break_color, "#4e8fd9");
        assert_eq!(dial.track, "#d5d1c8");
        assert_eq!(dial.ink, "#202421");
        assert_eq!(dial.background, "#f4f1ea");

        let value = serde_json::to_value(&entry).expect("the entry should serialise");
        assert_eq!(value["dial"]["break"], json!("#4e8fd9"));
        assert_eq!(value["dial"]["progress"], json!("#f05a47"));
        assert_eq!(value["ambient"], Value::Null);
    }

    #[test]
    fn ambient_volume_defaults_and_is_clamped() {
        let mut manifest = ambient_manifest();
        manifest["ambient"] = json!({ "noise": "brown" });
        assert!(
            (parse_value(&manifest)
                .expect("volume is optional")
                .ambient
                .expect("ambient config")
                .volume
                - super::AMBIENT_VOLUME_DEFAULT)
                .abs()
                < f64::EPSILON
        );

        manifest["ambient"] = json!({ "noise": "white", "volume": 9.5 });
        assert!(
            (parse_value(&manifest)
                .expect("an out-of-range volume is clamped")
                .ambient
                .expect("ambient config")
                .volume
                - 1.0)
                .abs()
                < f64::EPSILON
        );

        manifest["ambient"] = json!({ "noise": "pink", "volume": -3 });
        assert!(
            parse_value(&manifest)
                .expect("an out-of-range volume is clamped")
                .ambient
                .expect("ambient config")
                .volume
                .abs()
                < f64::EPSILON
        );
    }

    #[test]
    fn missing_or_invalid_required_fields_are_rejected() {
        let mut manifest = ambient_manifest();
        manifest.as_object_mut().unwrap().remove("kind");
        assert_rejected(&manifest, "kind");

        let mut manifest = ambient_manifest();
        manifest.as_object_mut().unwrap().remove("name");
        assert_rejected(&manifest, "name");

        let mut manifest = ambient_manifest();
        manifest.as_object_mut().unwrap().remove("version");
        assert_rejected(&manifest, "version");

        let mut manifest = ambient_manifest();
        manifest["name"] = json!("   ");
        assert_rejected(&manifest, "name");

        let mut manifest = ambient_manifest();
        manifest["version"] = json!("");
        assert_rejected(&manifest, "version");

        let mut manifest = ambient_manifest();
        manifest["description"] = json!("x".repeat(281));
        assert_rejected(&manifest, "description");

        let mut manifest = ambient_manifest();
        manifest["author"] = json!("x".repeat(81));
        assert_rejected(&manifest, "author");

        let mut manifest = ambient_manifest();
        manifest.as_object_mut().unwrap().remove("ambient");
        assert_rejected(&manifest, "ambient");

        let mut manifest = dial_manifest();
        manifest.as_object_mut().unwrap().remove("dial");
        assert_rejected(&manifest, "dial");

        let mut manifest = ambient_manifest();
        manifest["kind"] = json!("music");
        assert_rejected(&manifest, "unknown variant");

        let mut manifest = ambient_manifest();
        manifest["ambient"] = json!({ "noise": "purple" });
        assert_rejected(&manifest, "unknown variant");

        let mut manifest = ambient_manifest();
        manifest["kind"] = json!("Ambient");
        assert_rejected(&manifest, "unknown variant");

        let mut manifest = dial_manifest();
        manifest["dial"].as_object_mut().unwrap().remove("break");
        assert_rejected(&manifest, "break");
    }

    #[test]
    fn bad_hex_colours_are_rejected() {
        for colour in [
            "#12", "#12345", "#1234567", "#gggggg", "123456", "", "#12345g",
        ] {
            let mut manifest = dial_manifest();
            manifest["dial"]["progress"] = json!(colour);
            assert_rejected(&manifest, "progress");
        }
    }

    #[test]
    fn hex_colour_forms_are_normalised() {
        for (input, expected) in [
            ("#abc", "#abc"),
            ("#ABCDEF", "#abcdef"),
            ("#AABBCCDD", "#aabbccdd"),
            (" #F05A47 ", "#f05a47"),
        ] {
            assert_eq!(
                normalize_hex_color("progress", input).expect("valid colour"),
                expected
            );
        }
    }

    #[test]
    fn plugin_ids_are_validated() {
        let longest_valid = "a".repeat(64);
        let too_long = "a".repeat(65);
        for valid in [
            "a",
            "com.example.rain",
            "plugin_1.x-y",
            longest_valid.as_str(),
        ] {
            assert!(is_valid_plugin_id(valid), "{valid:?} should be valid");
        }
        for invalid in [
            "",
            "Com.Example.Rain",
            "rain noise",
            "rain/noise",
            "com.example.rain!",
            "com.example.é",
            too_long.as_str(),
        ] {
            assert!(
                !is_valid_plugin_id(invalid),
                "{invalid:?} should be invalid"
            );
        }

        let mut manifest = ambient_manifest();
        manifest["id"] = json!("Com.Example.Rain");
        assert_rejected(&manifest, "invalid plugin id");
    }

    #[test]
    fn scan_ignores_nested_missing_and_invalid_manifests_and_sorts() {
        let directory = TempDir::new("plugins-scan");
        let root = directory.path();

        let mut second = ambient_manifest();
        second["id"] = json!("com.example.second");
        write_manifest(root, "z-folder", &second.to_string());

        let mut first = dial_manifest();
        first["id"] = json!("com.example.first");
        write_manifest(root, "a-folder", &first.to_string());

        // More than one level deep is not a plugin.
        let nested = plugin_folder(root, "outer");
        let inner = plugin_folder(&nested, "inner");
        fs::write(inner.join("plugin.json"), dial_manifest().to_string())
            .expect("the nested manifest should be writable");

        // A folder without a manifest, a broken manifest, a plain file and a
        // stray manifest in the plugins root are all ignored.
        plugin_folder(root, "empty-folder");
        write_manifest(root, "broken-folder", "{ not a manifest");
        fs::write(root.join("README.txt"), b"not a plugin").expect("the file should be writable");
        fs::write(root.join("plugin.json"), dial_manifest().to_string())
            .expect("the stray manifest should be writable");

        let plugins = scan_plugins(root).expect("the scan should succeed");
        let ids: Vec<&str> = plugins
            .iter()
            .map(|plugin| plugin.entry.id.as_str())
            .collect();
        assert_eq!(ids, ["com.example.first", "com.example.second"]);
    }

    #[test]
    fn scan_creates_a_missing_directory() {
        let directory = TempDir::new("plugins-create");
        let missing = directory.path().join("not-created-yet");
        assert!(
            scan_plugins(&missing)
                .expect("the scan should succeed")
                .is_empty()
        );
        assert!(missing.is_dir());
    }

    #[test]
    fn oversized_manifests_are_ignored() {
        let directory = TempDir::new("plugins-oversized");
        let root = directory.path();
        let contents = ambient_manifest().to_string();

        let oversized = plugin_folder(root, "oversized");
        let mut bytes = contents.clone().into_bytes();
        bytes.resize(usize::try_from(MAX_MANIFEST_BYTES).unwrap() + 1, b' ');
        fs::write(oversized.join("plugin.json"), &bytes).expect("the manifest should be writable");

        assert!(
            scan_plugins(root)
                .expect("the scan should succeed")
                .is_empty(),
            "a manifest above the size limit must be skipped"
        );

        // Exactly the limit is still accepted.
        let boundary = plugin_folder(root, "boundary");
        let mut bytes = contents.into_bytes();
        bytes.resize(usize::try_from(MAX_MANIFEST_BYTES).unwrap(), b' ');
        fs::write(boundary.join("plugin.json"), &bytes).expect("the manifest should be writable");
        assert_eq!(
            scan_plugins(root).expect("the scan should succeed").len(),
            1
        );
    }

    #[test]
    fn scan_caps_the_number_of_plugins() {
        let directory = TempDir::new("plugins-cap");
        let root = directory.path();
        for index in 0..MAX_PLUGINS + 5 {
            let manifest = json!({
                "id": format!("plugin-{index:03}"),
                "name": format!("Plugin {index}"),
                "version": "1.0.0",
                "kind": "ambient",
                "ambient": { "noise": "white" }
            });
            write_manifest(root, &format!("folder-{index:03}"), &manifest.to_string());
        }

        let plugins = scan_plugins(root).expect("the scan should succeed");
        assert_eq!(plugins.len(), MAX_PLUGINS);
        assert_eq!(
            plugins.first().map(|plugin| plugin.entry.id.as_str()),
            Some("plugin-000")
        );
        assert_eq!(
            plugins.last().map(|plugin| plugin.entry.id.as_str()),
            Some("plugin-063")
        );
    }

    #[test]
    fn manifests_tolerate_a_utf8_bom() {
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend_from_slice(ambient_manifest().to_string().as_bytes());
        let entry =
            parse_manifest(&bytes, Path::new(".")).expect("a BOM prefixed manifest should parse");
        assert_eq!(entry.id, "com.example.rain");
    }

    #[test]
    fn settings_are_parsed_and_match_the_contract_shape() {
        let mut manifest = ambient_manifest();
        manifest["settings"] = all_setting_variants();
        let entry = parse_value(&manifest).expect("all four setting variants should parse");
        assert_eq!(entry.settings.len(), 4);

        let PluginSetting::Select {
            key,
            icon,
            options,
            default,
        } = &entry.settings[0]
        else {
            panic!("the first setting should be a select");
        };
        assert_eq!(key, "noise");
        assert_eq!(icon, "waves");
        assert_eq!(default, "white");
        assert_eq!(
            options,
            &[
                PluginSettingOption {
                    value: "white".to_string(),
                    label: "White".to_string(),
                    icon: None,
                },
                PluginSettingOption {
                    value: "pink".to_string(),
                    label: "Pink".to_string(),
                    icon: Some("waves".to_string()),
                },
            ]
        );

        let PluginSetting::Number {
            key,
            icon,
            min,
            max,
            step,
            default,
        } = &entry.settings[1]
        else {
            panic!("the second setting should be a number");
        };
        assert_eq!(key, "volume");
        assert_eq!(icon, "volume");
        assert!((*min - 0.0).abs() < f64::EPSILON);
        assert!((*max - 100.0).abs() < f64::EPSILON);
        assert!((*step - 5.0).abs() < f64::EPSILON);
        assert!((*default - 40.0).abs() < f64::EPSILON);

        let PluginSetting::Toggle { key, icon, default } = &entry.settings[2] else {
            panic!("the third setting should be a toggle");
        };
        assert_eq!(key, "soft");
        assert_eq!(icon, "bell");
        assert!(*default);

        let PluginSetting::Color { key, icon, default } = &entry.settings[3] else {
            panic!("the fourth setting should be a colour");
        };
        assert_eq!(key, "progress");
        assert_eq!(icon, "palette");
        assert_eq!(default, "#f05a47");

        let value = serde_json::to_value(&entry).expect("the entry should serialise");
        assert_eq!(
            value["settings"],
            json!([
                {
                    "type": "select",
                    "key": "noise",
                    "icon": "waves",
                    "options": [
                        { "value": "white", "label": "White", "icon": null },
                        { "value": "pink", "label": "Pink", "icon": "waves" }
                    ],
                    "default": "white"
                },
                {
                    "type": "number",
                    "key": "volume",
                    "icon": "volume",
                    "min": 0.0,
                    "max": 100.0,
                    "step": 5.0,
                    "default": 40.0
                },
                { "type": "toggle", "key": "soft", "icon": "bell", "default": true },
                {
                    "type": "color",
                    "key": "progress",
                    "icon": "palette",
                    "default": "#f05a47"
                }
            ])
        );
    }

    #[test]
    fn legacy_manifests_without_settings_expose_an_empty_array() {
        let entry = parse_value(&ambient_manifest()).expect("a manifest without settings is valid");
        assert!(entry.settings.is_empty());
        let value = serde_json::to_value(&entry).expect("the entry should serialise");
        assert_eq!(value["settings"], json!([]));
    }

    #[test]
    fn select_options_are_normalised() {
        let options = json!([
            { "value": "white", "label": "  White  " },
            { "value": "pink", "label": "Pink", "icon": "waves" }
        ]);
        let settings = assert_settings_accepted(json!([select_setting(options, json!("white"))]));
        let PluginSetting::Select { options, .. } = &settings[0] else {
            panic!("the setting should be a select");
        };
        assert_eq!(options[0].label, "White", "labels must be trimmed");
        assert_eq!(options[0].icon, None);
        assert_eq!(options[1].icon.as_deref(), Some("waves"));

        let value = serde_json::to_value(&settings[0]).expect("the setting should serialise");
        assert_eq!(value["options"][0]["icon"], Value::Null);
        assert_eq!(value["options"][1]["label"], json!("Pink"));
    }

    #[test]
    fn select_rejects_bad_options() {
        let too_few = select_setting(
            json!([{ "value": "white", "label": "White" }]),
            json!("white"),
        );
        assert_settings_rejected(json!([too_few]), "needs 2..=32 options");

        let options: Vec<Value> = (0..33)
            .map(|index| json!({ "value": format!("choice-{index:02}"), "label": format!("Choice {index}") }))
            .collect();
        assert_settings_rejected(
            json!([select_setting(Value::Array(options), json!("choice-00"))]),
            "needs 2..=32 options",
        );

        let mut bad_value = valid_select_options();
        bad_value[0]["value"] = json!("White");
        assert_settings_rejected(
            json!([select_setting(bad_value, json!("White"))]),
            "invalid value",
        );

        let long_value = "a".repeat(33);
        let mut too_long_value = valid_select_options();
        too_long_value[0]["value"] = json!(long_value);
        assert_settings_rejected(
            json!([select_setting(too_long_value, json!(long_value))]),
            "invalid value",
        );

        let duplicate_value = json!([
            { "value": "white", "label": "White" },
            { "value": "white", "label": "White again" }
        ]);
        assert_settings_rejected(
            json!([select_setting(duplicate_value, json!("white"))]),
            "duplicate option value",
        );

        let blank_label = json!([
            { "value": "white", "label": "   " },
            { "value": "pink", "label": "Pink" }
        ]);
        assert_settings_rejected(
            json!([select_setting(blank_label, json!("white"))]),
            "label must be 1..=24 characters",
        );

        let long_label = json!([
            { "value": "white", "label": "x".repeat(25) },
            { "value": "pink", "label": "Pink" }
        ]);
        assert_settings_rejected(
            json!([select_setting(long_label, json!("white"))]),
            "label must be 1..=24 characters",
        );

        let bad_icon = json!([
            { "value": "white", "label": "White", "icon": "Waves" },
            { "value": "pink", "label": "Pink" }
        ]);
        assert_settings_rejected(
            json!([select_setting(bad_icon, json!("white"))]),
            "invalid option icon",
        );

        assert_settings_rejected(
            json!([select_setting(valid_select_options(), json!("brown"))]),
            "not one of the option values",
        );
    }

    #[test]
    fn select_accepts_the_minimum_and_maximum_option_counts() {
        let settings = assert_settings_accepted(json!([select_setting(
            valid_select_options(),
            json!("pink")
        )]));
        let PluginSetting::Select { options, .. } = &settings[0] else {
            panic!("the setting should be a select");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(options[1].label, "Pink");

        let options: Vec<Value> = (0..16)
            .map(|index| {
                let value = format!("choice-{index:02}");
                json!({ "value": value, "label": format!("Choice {index}") })
            })
            .collect();
        assert_eq!(options.len(), 16);
        let settings = assert_settings_accepted(json!([select_setting(
            Value::Array(options),
            json!("choice-15")
        )]));
        let PluginSetting::Select {
            options, default, ..
        } = &settings[0]
        else {
            panic!("the setting should be a select");
        };
        assert_eq!(options.len(), 16);
        assert_eq!(default, "choice-15");
    }

    #[test]
    fn setting_keys_are_validated() {
        for key in ["", "Noise", "noise setting", "noise!", "noise.", "é"] {
            let setting = json!({
                "key": key,
                "type": "toggle",
                "icon": "bell",
                "default": true
            });
            assert_settings_rejected(json!([setting]), "invalid setting key");
        }

        let too_long = "a".repeat(33);
        let setting = json!({
            "key": too_long,
            "type": "toggle",
            "icon": "bell",
            "default": true
        });
        assert_settings_rejected(json!([setting]), "invalid setting key");

        let longest_valid = "a".repeat(32);
        for valid in ["a", "noise", "volume-1", "a_b", longest_valid.as_str()] {
            let setting = json!({
                "key": valid,
                "type": "toggle",
                "icon": "bell",
                "default": true
            });
            assert_settings_accepted(json!([setting]));
        }
    }

    #[test]
    fn setting_icons_are_validated() {
        for icon in ["", " ", "Waves", "waves_", "waves2", "é"] {
            let setting = json!({
                "key": "soft",
                "type": "toggle",
                "icon": icon,
                "default": true
            });
            assert_settings_rejected(json!([setting]), "invalid setting icon");
        }

        let too_long = "a".repeat(33);
        let setting = json!({
            "key": "soft",
            "type": "toggle",
            "icon": too_long,
            "default": true
        });
        assert_settings_rejected(json!([setting]), "invalid setting icon");

        let longest_valid = "a".repeat(32);
        for valid in ["waves", "bell", "-", "a-b", longest_valid.as_str()] {
            let setting = json!({
                "key": "soft",
                "type": "toggle",
                "icon": valid,
                "default": true
            });
            assert_settings_accepted(json!([setting]));
        }
    }

    #[test]
    fn duplicate_and_too_many_settings_are_rejected() {
        let first = json!({ "key": "soft", "type": "toggle", "icon": "bell", "default": true });
        let second = json!({ "key": "soft", "type": "color", "icon": "bell", "default": "#abc" });
        assert_settings_rejected(json!([first, second]), "duplicate setting key");

        let settings: Vec<Value> = (0..MAX_PLUGIN_SETTINGS)
            .map(|index| {
                json!({
                    "key": format!("setting-{index:02}"),
                    "type": "toggle",
                    "icon": "bell",
                    "default": true
                })
            })
            .collect();
        assert_eq!(
            assert_settings_accepted(Value::Array(settings.clone())).len(),
            MAX_PLUGIN_SETTINGS
        );

        let mut too_many = settings;
        too_many.push(json!({
            "key": "setting-extra",
            "type": "toggle",
            "icon": "bell",
            "default": true
        }));
        assert_settings_rejected(Value::Array(too_many), "at most 24 settings");
    }

    #[test]
    fn number_settings_are_validated() {
        let number = |min: f64, max: f64, step: f64, default: f64| {
            json!({
                "key": "volume",
                "type": "number",
                "icon": "volume",
                "min": min,
                "max": max,
                "step": step,
                "default": default
            })
        };

        assert_settings_rejected(
            json!([number(10.0, 10.0, 1.0, 10.0)]),
            "smaller than \"max\"",
        );
        assert_settings_rejected(json!([number(0.0, 100.0, 0.0, 10.0)]), "greater than zero");
        assert_settings_rejected(json!([number(0.0, 100.0, -5.0, 10.0)]), "greater than zero");
        assert_settings_rejected(json!([number(0.0, 100.0, 5.0, -1.0)]), "outside [0, 100]");
        assert_settings_rejected(json!([number(0.0, 100.0, 5.0, 101.0)]), "outside [0, 100]");

        // The bounds are inclusive: both ends and any step size are accepted.
        for (min, max, step, default) in [
            (0.0, 100.0, 5.0, 40.0),
            (0.0, 100.0, 5.0, 0.0),
            (0.0, 100.0, 5.0, 100.0),
            (-10.5, 10.5, 0.25, 0.0),
        ] {
            assert_settings_accepted(json!([number(min, max, step, default)]));
        }
    }

    #[test]
    fn non_finite_number_fields_are_rejected() {
        let number = |min: f64, max: f64, step: f64, default: f64| RawPluginSetting::Number {
            key: "volume".to_string(),
            icon: "volume".to_string(),
            min,
            max,
            step,
            default,
        };

        for setting in [
            number(0.0, f64::INFINITY, 1.0, 1.0),
            number(f64::NEG_INFINITY, 100.0, 1.0, 1.0),
            number(0.0, f64::NAN, 1.0, 1.0),
            number(0.0, 100.0, f64::NAN, 1.0),
        ] {
            let error = setting
                .validate(Path::new("."))
                .expect_err("non-finite bounds must be rejected");
            assert!(
                error.contains("finite"),
                "expected a finite-number error, got {error:?}"
            );
        }

        for default in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = number(0.0, 100.0, 1.0, default)
                .validate(Path::new("."))
                .expect_err("a non-finite default must be rejected");
            assert!(
                error.contains("finite"),
                "expected a finite-default error, got {error:?}"
            );
        }
    }

    #[test]
    fn toggle_requires_a_boolean_default() {
        assert_settings_rejected(
            json!([{
                "key": "soft",
                "type": "toggle",
                "icon": "bell",
                "default": "yes"
            }]),
            "boolean",
        );
        assert_settings_rejected(
            json!([{
                "key": "soft",
                "type": "toggle",
                "icon": "bell",
                "default": 1
            }]),
            "boolean",
        );
    }

    #[test]
    fn unknown_setting_types_are_rejected() {
        assert_settings_rejected(
            json!([{
                "key": "mode",
                "type": "slider",
                "icon": "waves",
                "default": "a"
            }]),
            "unknown variant",
        );
        assert_settings_rejected(
            json!([{
                "key": "mode",
                "type": "Select",
                "icon": "waves"
            }]),
            "unknown variant",
        );
    }

    #[test]
    fn color_settings_are_normalised_and_validated() {
        for (input, expected) in [
            ("#abc", "#abc"),
            ("#F05A47", "#f05a47"),
            ("#AABBCCDD", "#aabbccdd"),
            (" #F05A47 ", "#f05a47"),
        ] {
            let settings = assert_settings_accepted(json!([{
                "key": "progress",
                "type": "color",
                "icon": "palette",
                "default": input
            }]));
            let PluginSetting::Color { default, .. } = &settings[0] else {
                panic!("the setting should be a colour");
            };
            assert_eq!(default, expected);
        }

        for input in [
            "#12", "#12345", "#1234567", "#gggggg", "123456", "", "#12345g", "#", "abc",
        ] {
            let setting = json!({
                "key": "progress",
                "type": "color",
                "icon": "palette",
                "default": input
            });
            assert_settings_rejected(json!([setting]), "invalid default colour");
        }
    }

    #[test]
    fn missing_required_setting_fields_are_rejected() {
        let cases = [
            (
                json!({ "type": "toggle", "icon": "bell", "default": true }),
                "missing field `key`",
            ),
            (
                json!({ "key": "soft", "type": "toggle", "default": true }),
                "missing field `icon`",
            ),
            (
                json!({ "key": "soft", "type": "toggle", "icon": "bell" }),
                "missing field `default`",
            ),
            (
                json!({ "key": "soft", "icon": "bell", "default": true }),
                "missing field `type`",
            ),
            (
                json!({
                    "key": "noise",
                    "type": "select",
                    "icon": "waves",
                    "default": "white"
                }),
                "missing field `options`",
            ),
            (
                json!({
                    "key": "volume",
                    "type": "number",
                    "icon": "volume",
                    "min": 0,
                    "max": 100,
                    "default": 40
                }),
                "missing field `step`",
            ),
        ];

        for (setting, expected) in cases {
            assert_settings_rejected(json!([setting]), expected);
        }
    }

    #[test]
    fn setting_key_pattern_is_validated() {
        let longest_valid = "a".repeat(32);
        for valid in ["a", "noise", "volume-1", "a_b", "0", longest_valid.as_str()] {
            assert!(is_valid_setting_key(valid), "{valid:?} should be valid");
        }
        let too_long = "a".repeat(33);
        for invalid in [
            "",
            "Noise",
            "noise setting",
            "noise!",
            "noise.",
            "é",
            too_long.as_str(),
        ] {
            assert!(
                !is_valid_setting_key(invalid),
                "{invalid:?} should be invalid"
            );
        }
    }

    #[test]
    fn text_settings_validate_max_length_and_default() {
        let settings = assert_settings_accepted(json!([
            { "key": "quote", "type": "text", "icon": "keyboard", "maxLength": 120, "default": "" },
            { "key": "short", "type": "text", "icon": "keyboard", "maxLength": 1, "default": "a" },
            { "key": "unicode", "type": "text", "icon": "keyboard", "maxLength": 2, "default": "éé" }
        ]));
        assert_eq!(settings.len(), 3);
        let PluginSetting::Text {
            key,
            icon,
            max_length,
            default,
        } = &settings[0]
        else {
            panic!("the first setting should be text");
        };
        assert_eq!(key, "quote");
        assert_eq!(icon, "keyboard");
        assert_eq!(*max_length, 120);
        assert_eq!(default, "");
        let PluginSetting::Text { max_length, .. } = &settings[1] else {
            panic!("the second setting should be text");
        };
        assert_eq!(*max_length, 1);

        let value = serde_json::to_value(&settings[0]).expect("the setting should serialise");
        assert_eq!(
            value,
            json!({
                "key": "quote",
                "type": "text",
                "icon": "keyboard",
                "maxLength": 120,
                "default": ""
            })
        );

        // The character count is measured in characters, not bytes.
        assert_settings_accepted(json!([
            { "key": "unicode", "type": "text", "icon": "keyboard", "maxLength": 3, "default": "日本語" }
        ]));

        // maxLength must be an integer in 1..=200.
        for max_length in [json!(0), json!(201)] {
            assert_settings_rejected(
                json!([{ "key": "quote", "type": "text", "icon": "keyboard", "maxLength": max_length, "default": "" }]),
                "maxLength",
            );
        }
        for max_length in [json!(1.5), json!("10"), json!(null)] {
            assert_settings_rejected(
                json!([{ "key": "quote", "type": "text", "icon": "keyboard", "maxLength": max_length, "default": "" }]),
                "invalid manifest JSON",
            );
        }
        assert_settings_rejected(
            json!([{ "key": "quote", "type": "text", "icon": "keyboard", "default": "" }]),
            "missing field `maxLength`",
        );

        // The default must fit into maxLength (exactly at the limit is fine).
        assert_settings_accepted(json!([
            { "key": "quote", "type": "text", "icon": "keyboard", "maxLength": 5, "default": "hello" }
        ]));
        assert_settings_rejected(
            json!([{ "key": "quote", "type": "text", "icon": "keyboard", "maxLength": 4, "default": "hello" }]),
            "more than maxLength",
        );
    }

    #[test]
    fn dropdown_settings_use_the_select_rules_and_wire_type() {
        let settings = assert_settings_accepted(json!([{
            "key": "tone",
            "type": "dropdown",
            "icon": "bell",
            "options": [
                { "value": "soft", "label": "  Soft  " },
                { "value": "hard", "label": "Hard", "icon": "bolt" }
            ],
            "default": "soft"
        }]));
        let PluginSetting::Dropdown {
            key,
            icon,
            options,
            default,
        } = &settings[0]
        else {
            panic!("the setting should be a dropdown");
        };
        assert_eq!(key, "tone");
        assert_eq!(icon, "bell");
        assert_eq!(default, "soft");
        assert_eq!(options[0].label, "Soft");
        assert_eq!(options[1].icon.as_deref(), Some("bolt"));

        let value = serde_json::to_value(&settings[0]).expect("the setting should serialise");
        assert_eq!(value["type"], json!("dropdown"));
        assert_eq!(value["options"][0]["icon"], Value::Null);

        // The same boundaries as `select` apply.
        assert_settings_rejected(
            json!([{
                "key": "tone",
                "type": "dropdown",
                "icon": "bell",
                "options": [{ "value": "soft", "label": "Soft" }],
                "default": "soft"
            }]),
            "needs 2..=32 options",
        );
        let options: Vec<Value> = (0..33)
            .map(|index| {
                json!({ "value": format!("tone-{index:02}"), "label": format!("Tone {index}") })
            })
            .collect();
        assert_settings_rejected(
            json!([{
                "key": "tone",
                "type": "dropdown",
                "icon": "bell",
                "options": options,
                "default": "tone-00"
            }]),
            "needs 2..=32 options",
        );
        assert_settings_rejected(
            json!([{
                "key": "tone",
                "type": "dropdown",
                "icon": "bell",
                "options": valid_select_options(),
                "default": "brown"
            }]),
            "not one of the option values",
        );
        let duplicate = json!([
            { "value": "soft", "label": "Soft" },
            { "value": "soft", "label": "Soft again" }
        ]);
        assert_settings_rejected(
            json!([{
                "key": "tone",
                "type": "dropdown",
                "icon": "bell",
                "options": duplicate,
                "default": "soft"
            }]),
            "duplicate option value",
        );
    }

    fn image_setting(image: &str) -> Value {
        json!({
            "key": "dial",
            "type": "image",
            "icon": "grid",
            "options": [
                { "value": "neon", "label": "Neon", "image": image },
                { "value": "soft", "label": null, "image": image }
            ],
            "default": "neon"
        })
    }

    #[test]
    fn image_settings_embed_files_as_base64_data_urls() {
        let directory = TempDir::new("plugins-image-embed");
        let plugin = plugin_folder(directory.path(), "dial");
        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
        write_plugin_file(&plugin, "assets/neon.svg", svg);
        let png = [0x89_u8, b'P', b'N', b'G', 0, 1, 2, 3];
        write_plugin_file(&plugin, "assets/soft.png", &png);

        let settings = assert_settings_accepted_in(
            &plugin,
            json!([{
                "key": "dial",
                "type": "image",
                "icon": "grid",
                "options": [
                    { "value": "neon", "label": "  Neon  ", "image": "assets/neon.svg" },
                    { "value": "soft", "image": "assets/soft.png" }
                ],
                "default": "neon"
            }]),
        );
        let PluginSetting::Image {
            key,
            icon,
            options,
            default,
        } = &settings[0]
        else {
            panic!("the setting should be an image strip");
        };
        assert_eq!(key, "dial");
        assert_eq!(icon, "grid");
        assert_eq!(default, "neon");
        assert_eq!(options.len(), 2);
        assert_eq!(options[0].label.as_deref(), Some("Neon"));
        assert_eq!(
            options[0].image,
            format!("data:image/svg+xml;base64,{}", base64_encode(svg))
        );
        assert_eq!(options[1].label, None);
        assert_eq!(
            options[1].image,
            format!("data:image/png;base64,{}", base64_encode(&png))
        );

        let entry = parse_value_in(&plugin, &{
            let mut manifest = ambient_manifest();
            manifest["settings"] = json!([{
                "key": "dial",
                "type": "image",
                "icon": "grid",
                "options": [
                    { "value": "neon", "label": "Neon", "image": "assets/neon.svg" },
                    { "value": "soft", "image": "assets/soft.png" }
                ],
                "default": "neon"
            }]);
            manifest
        })
        .expect("the image options are valid");
        let value = serde_json::to_value(&entry).expect("the entry should serialise");
        assert_eq!(value["settings"][0]["type"], json!("image"));
        assert_eq!(value["settings"][0]["options"][0]["label"], json!("Neon"));
        assert_eq!(
            value["settings"][0]["options"][1]["label"],
            Value::Null,
            "an absent image label must serialise as null"
        );
        assert!(
            value["settings"][0]["options"][0]["image"]
                .as_str()
                .expect("the image is a string")
                .starts_with("data:image/svg+xml;base64,")
        );
        assert!(
            value["settings"][0]["options"][1]["image"]
                .as_str()
                .expect("the image is a string")
                .starts_with("data:image/png;base64,")
        );
    }

    #[test]
    fn image_settings_reject_unsafe_paths_and_invalid_files() {
        let directory = TempDir::new("plugins-image-reject");
        let plugin = plugin_folder(directory.path(), "dial");
        write_plugin_file(&plugin, "assets/ok.png", b"ok");
        fs::create_dir_all(plugin.join("assets/folder.png"))
            .expect("the fixture folder should exist");

        let cases = [
            ("/etc/passwd.png", "must not be an absolute path"),
            ("C:/assets/ok.png", "relative path"),
            ("assets\\ok.png", "relative path"),
            ("../outside.png", "path components"),
            ("assets/../outside.png", "path components"),
            ("./assets/ok.png", "path components"),
            ("", "1..=128 characters"),
            ("assets/ok.gif", "extensions png"),
            ("assets/missing.png", "failed to inspect"),
            ("assets/folder.png", "not a regular file"),
        ];
        for (image, expected) in cases {
            assert_settings_rejected_in(&plugin, json!([image_setting(image)]), expected);
        }

        let too_long = format!("assets/{}.png", "a".repeat(120));
        assert_settings_rejected_in(
            &plugin,
            json!([image_setting(&too_long)]),
            "1..=128 characters",
        );

        let oversized = vec![b'x'; usize::try_from(MAX_IMAGE_BYTES).unwrap() + 1];
        write_plugin_file(&plugin, "assets/big.png", &oversized);
        assert_settings_rejected_in(
            &plugin,
            json!([image_setting("assets/big.png")]),
            "image limit",
        );

        // Exactly the limit and a zero byte file are both acceptable.
        let boundary = vec![b'x'; usize::try_from(MAX_IMAGE_BYTES).unwrap()];
        write_plugin_file(&plugin, "assets/boundary.png", &boundary);
        write_plugin_file(&plugin, "assets/empty.png", b"");
        assert_settings_accepted_in(
            &plugin,
            json!([{
                "key": "dial",
                "type": "image",
                "icon": "grid",
                "options": [
                    { "value": "boundary", "image": "assets/boundary.png" },
                    { "value": "empty", "image": "assets/empty.png" }
                ],
                "default": "boundary"
            }]),
        );
    }

    #[test]
    fn image_mime_types_match_the_extensions() {
        for (path, expected) in [
            ("assets/a.png", "image/png"),
            ("assets/a.PNG", "image/png"),
            ("assets/a.jpg", "image/jpeg"),
            ("assets/a.JPEG", "image/jpeg"),
            ("assets/a.webp", "image/webp"),
            ("assets/a.svg", "image/svg+xml"),
        ] {
            assert_eq!(
                super::image_mime(path).expect("the extension should be supported"),
                expected,
                "{path:?}"
            );
        }
        for path in [
            "assets/a.gif",
            "assets/a",
            "assets/a.png.txt",
            "assets/.png",
        ] {
            assert!(
                super::image_mime(path).is_err(),
                "{path:?} should not be a supported image"
            );
        }
    }

    #[test]
    fn image_settings_validate_options_and_labels() {
        let directory = TempDir::new("plugins-image-options");
        let plugin = plugin_folder(directory.path(), "dial");
        write_plugin_file(&plugin, "assets/ok.png", b"ok");
        let image = "assets/ok.png";

        let no_options = json!([{
            "key": "dial",
            "type": "image",
            "icon": "grid",
            "options": [],
            "default": "neon"
        }]);
        assert_settings_rejected_in(&plugin, no_options, "needs 1..=16 options");

        let options: Vec<Value> = (0..33)
            .map(|index| json!({ "value": format!("tile-{index:02}"), "image": image }))
            .collect();
        assert_settings_rejected_in(
            &plugin,
            json!([{
                "key": "dial",
                "type": "image",
                "icon": "grid",
                "options": options,
                "default": "tile-00"
            }]),
            "needs 1..=16 options",
        );

        let duplicate = json!([
            { "value": "neon", "image": image },
            { "value": "neon", "image": image }
        ]);
        assert_settings_rejected_in(
            &plugin,
            json!([{
                "key": "dial",
                "type": "image",
                "icon": "grid",
                "options": duplicate,
                "default": "neon"
            }]),
            "duplicate option value",
        );

        let bad_label = json!([{
            "key": "dial",
            "type": "image",
            "icon": "grid",
            "options": [
                { "value": "neon", "label": "   ", "image": image },
                { "value": "soft", "image": image }
            ],
            "default": "neon"
        }]);
        assert_settings_rejected_in(&plugin, bad_label, "label must be 1..=24 characters");

        assert_settings_rejected_in(
            &plugin,
            json!([{
                "key": "dial",
                "type": "image",
                "icon": "grid",
                "options": [
                    { "value": "neon", "image": image },
                    { "value": "soft", "image": image }
                ],
                "default": "hard"
            }]),
            "not one of the option values",
        );
    }

    #[test]
    fn javascript_code_block_matches_the_contract_shape() {
        let directory = TempDir::new("plugins-code-js");
        let plugin = plugin_folder(directory.path(), "js");
        write_plugin_file(&plugin, "main.js", b"orbit.log('hi');\n");

        let manifest = code_manifest(json!({
            "runtime": "javascript",
            "entry": "main.js",
            "args": ["--flag", "value"],
            "hooks": ["app.started", "timer.started", "heartbeat"],
            "heartbeat": { "mode": "periodic", "intervalSec": 30 }
        }));
        let entry =
            parse_value_in(&plugin, &manifest).expect("a valid javascript code block parses");
        let code = entry.code.as_ref().expect("the code block is present");
        assert_eq!(code.runtime, PluginCodeRuntime::JavaScript);
        assert_eq!(code.entry, "main.js");
        assert_eq!(code.interpreter, None);
        assert_eq!(code.args, ["--flag", "value"]);
        assert_eq!(
            code.hooks,
            [
                PluginHook::AppStarted,
                PluginHook::TimerStarted,
                PluginHook::Heartbeat
            ]
        );
        let heartbeat = code.heartbeat.clone().expect("the heartbeat is present");
        assert_eq!(heartbeat.mode, super::HeartbeatMode::Periodic);
        assert!((heartbeat.interval_sec - 30.0).abs() < f64::EPSILON);
        assert_eq!(heartbeat.mean_sec, 0.0);
        assert_eq!(heartbeat.stddev_sec, 0.0);
        assert_eq!(heartbeat.min_sec, 0.0);
        assert_eq!(heartbeat.max_sec, 0.0);

        let value = serde_json::to_value(&entry).expect("the entry should serialise");
        assert_eq!(
            value["code"],
            json!({
                "runtime": "javascript",
                "entry": "main.js",
                "interpreter": null,
                "args": ["--flag", "value"],
                "hooks": ["app.started", "timer.started", "heartbeat"],
                "heartbeat": {
                    "mode": "periodic",
                    "intervalSec": 30.0,
                    "intervalSetting": null,
                    "meanSec": 0.0,
                    "stddevSec": 0.0,
                    "minSec": 0.0,
                    "maxSec": 0.0
                }
            })
        );
    }

    #[test]
    fn executable_code_block_accepts_an_interpreter_and_normal_heartbeat() {
        let directory = TempDir::new("plugins-code-exec");
        let plugin = plugin_folder(directory.path(), "exec");
        write_plugin_file(&plugin, "scripts/tick.py", b"print('tick')\n");

        let manifest = code_manifest(json!({
            "runtime": "executable",
            "entry": "scripts/tick.py",
            "interpreter": " python ",
            "args": ["-u"],
            "hooks": ["heartbeat", "session.completed"],
            "heartbeat": {
                "mode": "normal",
                "meanSec": 60,
                "stddevSec": 5,
                "minSec": 10,
                "maxSec": 120
            }
        }));
        let entry =
            parse_value_in(&plugin, &manifest).expect("a valid executable code block parses");
        let code = entry.code.as_ref().expect("the code block is present");
        assert_eq!(code.runtime, PluginCodeRuntime::Executable);
        assert_eq!(code.interpreter.as_deref(), Some("python"));
        assert_eq!(code.entry, "scripts/tick.py");
        let heartbeat = code.heartbeat.clone().expect("the heartbeat is present");
        assert_eq!(heartbeat.mode, super::HeartbeatMode::Normal);
        assert_eq!(heartbeat.interval_sec, 0.0);
        assert!((heartbeat.mean_sec - 60.0).abs() < f64::EPSILON);
        assert!((heartbeat.stddev_sec - 5.0).abs() < f64::EPSILON);
        assert!((heartbeat.min_sec - 10.0).abs() < f64::EPSILON);
        assert!((heartbeat.max_sec - 120.0).abs() < f64::EPSILON);
    }

    #[test]
    fn periodic_heartbeat_can_reference_a_number_setting() {
        let directory = TempDir::new("plugins-heartbeat-setting");
        let plugin = plugin_folder(directory.path(), "js");
        write_plugin_file(&plugin, "main.js", b"orbit.log('hi');\n");

        let number_setting = || {
            json!({
                "key": "interval_sec",
                "type": "number",
                "icon": "clock",
                "min": 10,
                "max": 3600,
                "step": 5,
                "default": 60
            })
        };
        let mut manifest = code_manifest(json!({
            "runtime": "javascript",
            "entry": "main.js",
            "hooks": ["heartbeat"],
            "heartbeat": {
                "mode": "periodic",
                "intervalSec": 60,
                "intervalSetting": "interval_sec"
            }
        }));
        manifest["settings"] = json!([number_setting()]);
        let entry = parse_value_in(&plugin, &manifest).expect("the heartbeat setting should parse");
        let heartbeat = entry
            .code
            .as_ref()
            .and_then(|code| code.heartbeat.as_ref())
            .expect("the heartbeat is present");
        assert_eq!(heartbeat.interval_setting.as_deref(), Some("interval_sec"));

        // Unknown keys, non-number settings and normal-mode references are rejected.
        for (settings, expected) in [
            (json!([]), "not declared in settings"),
            (
                json!([{
                    "key": "interval_sec",
                    "type": "text",
                    "icon": "keyboard",
                    "maxLength": 10,
                    "default": "60"
                }]),
                "must reference a number setting",
            ),
        ] {
            let mut broken = manifest.clone();
            broken["settings"] = settings;
            let error = parse_value_in(&plugin, &broken).expect_err("the manifest should fail");
            assert!(
                error.contains(expected),
                "expected an error containing {expected:?}, got {error:?}"
            );
        }

        let mut normal = code_manifest(json!({
            "runtime": "javascript",
            "entry": "main.js",
            "hooks": ["heartbeat"],
            "heartbeat": {
                "mode": "normal",
                "meanSec": 60,
                "stddevSec": 5,
                "minSec": 10,
                "maxSec": 120,
                "intervalSetting": "intervalSec"
            }
        }));
        normal["settings"] = json!([number_setting()]);
        let error = parse_value_in(&plugin, &normal).expect_err("normal mode must fail");
        assert!(
            error.contains("only supported for periodic"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn code_blocks_reject_unsafe_entries_and_invalid_fields() {
        let directory = TempDir::new("plugins-code-reject");
        let plugin = plugin_folder(directory.path(), "js");
        write_plugin_file(&plugin, "main.js", b"ok");
        write_plugin_file(&plugin, "notes.txt", b"ok");
        fs::create_dir_all(plugin.join("folder.js")).expect("the fixture folder should exist");

        let cases = [
            (
                json!({ "runtime": "javascript", "entry": "../escape.js", "hooks": ["heartbeat"] }),
                "invalid code entry",
            ),
            (
                json!({ "runtime": "javascript", "entry": "C:/escape.js", "hooks": ["heartbeat"] }),
                "invalid code entry",
            ),
            (
                json!({ "runtime": "javascript", "entry": "dir\\escape.js", "hooks": ["heartbeat"] }),
                "invalid code entry",
            ),
            (
                json!({ "runtime": "javascript", "entry": "missing.js", "hooks": ["heartbeat"] }),
                "invalid code entry",
            ),
            (
                json!({ "runtime": "javascript", "entry": "folder.js", "hooks": ["heartbeat"] }),
                "not a regular file",
            ),
            (
                json!({ "runtime": "javascript", "entry": "notes.txt", "hooks": ["heartbeat"] }),
                "must be a .js file",
            ),
            (
                json!({
                    "runtime": "javascript",
                    "entry": "main.js",
                    "interpreter": "node",
                    "hooks": ["heartbeat"]
                }),
                "interpreter",
            ),
            (
                json!({ "runtime": "javascript", "entry": "main.js", "hooks": ["nope"] }),
                "unknown variant",
            ),
            (
                json!({ "runtime": "javascript", "entry": "main.js", "hooks": [] }),
                "must list 1..=10 hooks",
            ),
            (
                json!({
                    "runtime": "javascript",
                    "entry": "main.js",
                    "hooks": [
                        "app.started",
                        "timer.started",
                        "timer.paused",
                        "timer.resumed",
                        "focus.started",
                        "focus.completed",
                        "break.started",
                        "break.completed",
                        "session.completed",
                        "heartbeat",
                        "heartbeat"
                    ]
                }),
                "must list 1..=10 hooks",
            ),
            (
                json!({
                    "runtime": "javascript",
                    "entry": "main.js",
                    "hooks": ["heartbeat", "heartbeat"]
                }),
                "duplicate hooks",
            ),
            (
                json!({
                    "runtime": "executable",
                    "entry": "main.js",
                    "interpreter": "py thon",
                    "hooks": ["heartbeat"]
                }),
                "invalid \"code.interpreter\"",
            ),
            (
                json!({
                    "runtime": "executable",
                    "entry": "missing.py",
                    "hooks": ["heartbeat"]
                }),
                "invalid code entry",
            ),
            (
                json!({
                    "runtime": "javascript",
                    "entry": "main.js",
                    "hooks": ["heartbeat"],
                    "args": ["1", "2", "3", "4", "5", "6", "7", "8", "9"]
                }),
                "at most 8 entries",
            ),
            (
                json!({
                    "runtime": "javascript",
                    "entry": "main.js",
                    "hooks": ["heartbeat"],
                    "args": ["a".repeat(129)]
                }),
                "at most 128 characters",
            ),
        ];
        for (code, expected) in cases {
            let manifest = code_manifest(code);
            let error = parse_value_in(&plugin, &manifest)
                .map(|entry| entry.code)
                .expect_err("the code block should be rejected");
            assert!(
                error.contains(expected),
                "expected an error containing {expected:?}, got {error:?}"
            );
        }

        // A code entry path above 128 characters is rejected before any file is
        // inspected.
        let long_entry = format!("{}.js", "a".repeat(126));
        assert_rejected_in(
            &plugin,
            &code_manifest(json!({
                "runtime": "javascript",
                "entry": long_entry,
                "hooks": ["heartbeat"]
            })),
            "invalid code entry",
        );
    }

    #[test]
    fn javascript_entries_are_size_bounded_and_utf8() {
        let directory = TempDir::new("plugins-code-js-file");
        let plugin = plugin_folder(directory.path(), "js");

        let too_large = vec![b' '; usize::try_from(MAX_JAVASCRIPT_BYTES).unwrap() + 1];
        write_plugin_file(&plugin, "big.js", &too_large);
        assert_rejected_in(
            &plugin,
            &code_manifest(json!({
                "runtime": "javascript",
                "entry": "big.js",
                "hooks": ["heartbeat"]
            })),
            "byte limit",
        );

        write_plugin_file(&plugin, "bad.js", &[0xFF, 0xFE, 0x00]);
        assert_rejected_in(
            &plugin,
            &code_manifest(json!({
                "runtime": "javascript",
                "entry": "bad.js",
                "hooks": ["heartbeat"]
            })),
            "UTF-8",
        );

        // Exactly the size limit is accepted.
        let boundary = vec![b' '; usize::try_from(MAX_JAVASCRIPT_BYTES).unwrap()];
        write_plugin_file(&plugin, "boundary.js", &boundary);
        parse_value_in(
            &plugin,
            &code_manifest(json!({
                "runtime": "javascript",
                "entry": "boundary.js",
                "hooks": ["heartbeat"]
            })),
        )
        .expect("an entry at the size limit is accepted");
    }

    #[test]
    fn heartbeats_are_validated_and_normalised() {
        let directory = TempDir::new("plugins-heartbeat");
        let plugin = plugin_folder(directory.path(), "js");
        write_plugin_file(&plugin, "main.js", b"ok");

        let parse_heartbeat = |heartbeat: Value| -> Result<PluginHeartbeat, String> {
            let manifest = code_manifest(json!({
                "runtime": "javascript",
                "entry": "main.js",
                "hooks": ["heartbeat"],
                "heartbeat": heartbeat
            }));
            parse_value_in(&plugin, &manifest)
                .map(|entry| entry.code.expect("code").heartbeat.expect("heartbeat"))
        };

        let periodic = parse_heartbeat(json!({ "mode": "periodic", "intervalSec": 10 }))
            .expect("the minimum period is accepted");
        assert_eq!(periodic.mode, super::HeartbeatMode::Periodic);
        assert_eq!(periodic.interval_sec, 10.0);
        assert_eq!(periodic.mean_sec, 0.0);

        let periodic = parse_heartbeat(json!({ "mode": "periodic", "intervalSec": 86400 }))
            .expect("the maximum period is accepted");
        assert_eq!(periodic.interval_sec, 86_400.0);

        for heartbeat in [
            json!({ "mode": "periodic" }),
            json!({ "mode": "periodic", "intervalSec": 9.9 }),
            json!({ "mode": "periodic", "intervalSec": 86_401 }),
            json!({ "mode": "periodic", "intervalSec": "30" }),
            json!({ "mode": "nope" }),
        ] {
            let error = parse_heartbeat(heartbeat).expect_err("the heartbeat should be rejected");
            assert!(!error.is_empty());
        }

        // Fields of the other mode are ignored for a periodic heartbeat.
        let periodic = parse_heartbeat(json!({
            "mode": "periodic",
            "intervalSec": 30,
            "meanSec": -1,
            "stddevSec": -1,
            "minSec": -1,
            "maxSec": -1
        }))
        .expect("unused periodic fields are ignored");
        assert_eq!(periodic.interval_sec, 30.0);
        assert_eq!(periodic.mean_sec, 0.0);

        // A complete normal heartbeat is accepted and its unused interval is 0.
        let normal = parse_heartbeat(json!({
            "mode": "normal",
            "meanSec": 60,
            "stddevSec": 0.1,
            "minSec": 5,
            "maxSec": 86_400
        }))
        .expect("the normal heartbeat is valid");
        assert_eq!(normal.mode, super::HeartbeatMode::Normal);
        assert_eq!(normal.interval_sec, 0.0);
        assert_eq!(normal.mean_sec, 60.0);
        assert_eq!(normal.stddev_sec, 0.1);
        assert_eq!(normal.min_sec, 5.0);
        assert_eq!(normal.max_sec, 86_400.0);

        for heartbeat in [
            json!({ "mode": "normal", "meanSec": 60, "stddevSec": 5, "minSec": 10 }),
            json!({ "mode": "normal", "meanSec": 9.9, "stddevSec": 5, "minSec": 5, "maxSec": 100 }),
            json!({ "mode": "normal", "meanSec": 60, "stddevSec": 0.0, "minSec": 5, "maxSec": 100 }),
            json!({ "mode": "normal", "meanSec": 60, "stddevSec": 5, "minSec": 4.9, "maxSec": 100 }),
            json!({ "mode": "normal", "meanSec": 60, "stddevSec": 5, "minSec": 100, "maxSec": 10 }),
            json!({ "mode": "normal", "meanSec": 200, "stddevSec": 5, "minSec": 10, "maxSec": 100 }),
        ] {
            let error = parse_heartbeat(heartbeat).expect_err("the heartbeat should be rejected");
            assert!(
                error.contains("heartbeat"),
                "expected a heartbeat error, got {error:?}"
            );
        }
    }

    #[test]
    fn base64_encoding_matches_the_standard_alphabet() {
        // RFC 4648 test vectors.
        for (input, expected) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
            ("hello world", "aGVsbG8gd29ybGQ="),
        ] {
            assert_eq!(base64_encode(input.as_bytes()), expected, "{input:?}");
        }
        assert_eq!(base64_encode(&[0x00, 0x00, 0x00]), "AAAA");
        assert_eq!(base64_encode(&[0xFF, 0xFF, 0xFF]), "////");
        assert_eq!(base64_encode(&[0xFB, 0xEF, 0xBE]), "++++");
    }

    #[test]
    fn javascript_source_is_served_only_for_javascript_plugins() {
        let directory = TempDir::new("plugins-js-source");
        let root = directory.path();

        let js = plugin_folder(root, "js-plugin");
        let mut manifest = ambient_manifest();
        manifest["id"] = json!("com.example.js");
        manifest["code"] = json!({
            "runtime": "javascript",
            "entry": "main.js",
            "hooks": ["app.started"]
        });
        write_plugin_file(&js, "main.js", b"orbit.log('hello');");
        write_manifest(root, "js-plugin", &manifest.to_string());

        let mut declarative = ambient_manifest();
        declarative["id"] = json!("com.example.declarative");
        write_manifest(root, "declarative", &declarative.to_string());

        let executable = plugin_folder(root, "exec-plugin");
        let mut manifest = ambient_manifest();
        manifest["id"] = json!("com.example.exec");
        manifest["code"] = json!({
            "runtime": "executable",
            "entry": "tick.py",
            "interpreter": "python",
            "hooks": ["heartbeat"]
        });
        write_plugin_file(&executable, "tick.py", b"print('tick')");
        write_manifest(root, "exec-plugin", &manifest.to_string());

        let installed = scan_plugins(root).expect("the scan should succeed");
        assert_eq!(
            javascript_source(&installed, "com.example.js").expect("the source should be read"),
            "orbit.log('hello');"
        );

        let error = javascript_source(&installed, "com.example.declarative")
            .expect_err("declarative plugins have no source");
        assert!(error.contains("declarative"), "got {error:?}");

        let error = javascript_source(&installed, "com.example.exec")
            .expect_err("executable plugins have no JS source");
        assert!(error.contains("no JavaScript source"), "got {error:?}");

        let error = javascript_source(&installed, "com.example.unknown")
            .expect_err("unknown plugins are rejected");
        assert!(error.contains("not installed"), "got {error:?}");
    }

    #[test]
    fn localized_metadata_is_validated_and_serialised() {
        let mut manifest = ambient_manifest();
        manifest["locales"] = json!({
            "zh": { "name": "雨声", "description": "柔和的雨声" }
        });
        let entry = parse_value(&manifest).expect("a Chinese translation is valid");
        let locale = &entry.locales["zh"];
        assert_eq!(locale.name, "雨声");
        assert_eq!(locale.description.as_deref(), Some("柔和的雨声"));

        let mut with_settings = ambient_manifest();
        with_settings["settings"] = json!([{
            "key": "tone",
            "type": "select",
            "icon": "waves",
            "default": "soft",
            "options": [
                { "value": "soft", "label": "Soft" },
                { "value": "hard", "label": "Hard" }
            ]
        }]);
        with_settings["locales"] = json!({
            "zh": {
                "name": "雨声",
                "settings": {
                    "tone": { "label": "音色", "options": { "soft": "柔和", "hard": "强烈" } }
                }
            }
        });
        let entry = parse_value(&with_settings).expect("translated setting labels are valid");
        let tone = &entry.locales["zh"].settings["tone"];
        assert_eq!(tone.label, "音色");
        assert_eq!(tone.options["soft"], "柔和");

        let mut unsupported = ambient_manifest();
        unsupported["locales"] = json!({ "fr": { "name": "Pluie" } });
        assert_rejected(&unsupported, "unsupported locale");

        let mut missing_name = ambient_manifest();
        missing_name["locales"] = json!({ "zh": { "description": "no name" } });
        assert_rejected(&missing_name, "name");
    }
}
