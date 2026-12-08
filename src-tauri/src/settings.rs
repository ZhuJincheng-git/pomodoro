//! Persisted application settings.
//!
//! [`AppSettings`] is the exact wire representation of `AppSettings` in
//! `src/types/contract.ts`. Every field is validated on the way in
//! (deserialisation) and again on the way out (writing, `update_settings`), so a
//! hand-edited or outdated settings file can never put the app into an invalid
//! state.
//!
//! The file lives at `<app_config_dir>/settings.json` and is written atomically
//! by [`crate::store`]. Unknown enum values degrade to their default and a fully
//! corrupt file is quarantined.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::engine::Rhythm;
use crate::plugins;
use crate::store::{self, LoadError};

/// Declares a string-valued enum whose deserialiser never fails: unknown values
/// are logged and replaced by the declared default.
macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident => $wire:literal,
            )+
        }
        default = $default:ident;
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
        pub enum $name {
            $(
                $(#[$variant_meta])*
                #[serde(rename = $wire)]
                $variant,
            )+
        }

        impl $name {
            /// Wire representation used by the IPC contract and the JSON files.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $wire,)+
                }
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::$default
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let raw = String::deserialize(deserializer)?;
                Ok(match raw.as_str() {
                    $($wire => Self::$variant,)+
                    other => {
                        log::warn!(
                            "unknown {} value {other:?}; using the default ({})",
                            stringify!($name),
                            stringify!($default),
                        );
                        Self::$default
                    }
                })
            }
        }
    };
}

string_enum! {
    /// Visual theme; kept in sync with the CSS `data-theme` attribute.
    pub enum ThemeId {
        /// Warm light palette.
        Sunrise => "sunrise",
        /// Cool grey palette.
        Graphite => "graphite",
        /// Dark palette.
        Midnight => "midnight",
    }
    default = Sunrise;
}

string_enum! {
    /// UI language shipped with the app.
    pub enum LanguageId {
        /// Simplified Chinese.
        Zh => "zh",
        /// English.
        En => "en",
    }
    default = Zh;
}

string_enum! {
    /// Built-in focus rhythm; `Custom` reads its numbers from
    /// [`AppSettings::custom_rhythm`].
    pub enum RhythmId {
        /// Standard 25/5/15 rhythm.
        Std => "std",
        /// Deep 45/10/20 rhythm.
        Deep => "deep",
        /// Light 15/3/10 rhythm.
        Light => "light",
        /// User defined rhythm.
        Custom => "custom",
    }
    default = Std;
}

string_enum! {
    /// Top-level view of the app shell.
    pub enum ViewId {
        /// The timer view.
        Timer => "timer",
        /// The plugin view (installed plugins; this replaced the old ambient
        /// sound view).
        Plugins => "plugins",
        /// The history view.
        History => "history",
        /// The settings view.
        Settings => "settings",
    }
    default = Timer;
}

string_enum! {
    /// How Orbit reminds the user when a segment completes.
    pub enum ReminderMode {
        /// Native operating-system notification.
        System => "system",
        /// In-app toast (the default).
        Toast => "toast",
        /// Fullscreen timer view, used for a deliberately stronger reminder.
        Enhanced => "enhanced",
    }
    default = Toast;
}

/// Allowed total session length, in minutes.
pub const TOTAL_MIN_MIN: u32 = 5;
/// Upper bound of the total session length, in minutes.
pub const TOTAL_MIN_MAX: u32 = 480;
/// Allowed focus block length, in minutes.
pub const FOCUS_MIN_MIN: u32 = 1;
/// Upper bound of a focus block, in minutes.
pub const FOCUS_MIN_MAX: u32 = 180;
/// Allowed short break length, in minutes.
pub const SHORT_MIN_MIN: u32 = 1;
/// Upper bound of a short break, in minutes.
pub const SHORT_MIN_MAX: u32 = 60;
/// Allowed long break length, in minutes.
pub const LONG_MIN_MIN: u32 = 1;
/// Upper bound of a long break, in minutes.
pub const LONG_MIN_MAX: u32 = 120;
/// Allowed long-break interval, in focus blocks.
pub const EVERY_MIN: u32 = 1;
/// Upper bound of the long-break interval, in focus blocks.
pub const EVERY_MAX: u32 = 12;
/// Maximum number of plugin-enabled states persisted in [`AppSettings::plugins`].
const MAX_PLUGIN_STATES: usize = 128;
/// Maximum number of trust states persisted in
/// [`AppSettings::trusted_plugins`].
const MAX_TRUSTED_PLUGIN_STATES: usize = 128;
/// Maximum number of plugin ids persisted in
/// [`AppSettings::plugin_settings`].
const MAX_PLUGIN_SETTING_IDS: usize = 128;
/// Maximum number of setting values persisted per plugin.
const MAX_PLUGIN_SETTING_VALUES: usize = 32;
/// Maximum number of keyboard shortcut bindings persisted.
const MAX_SHORTCUT_BINDINGS: usize = 16;
/// Actions whose keys can be rebound by the user.
const SHORTCUT_ACTIONS: [&str; 9] = [
    "toggle",
    "reset",
    "next",
    "prev",
    "viewTimer",
    "viewPlugins",
    "viewHistory",
    "viewSettings",
    "mini",
];
/// Maximum length, in characters, of a persisted string setting value.
///
/// This is deliberately larger than the largest `text` setting `maxLength`
/// ([`crate::plugins`] caps it at 200) so that a user's free-text value always
/// survives the settings round-trip instead of silently falling back to its
/// default.
const MAX_PLUGIN_SETTING_STRING_CHARS: usize = 256;

/// Values persisted for the declarative settings of one plugin, keyed by the
/// setting's `key`.
///
/// Values are [`serde_json::Value`]s on purpose: Rust cannot validate them
/// against the plugin schema because the declaring plugin may no longer be
/// installed. Only the generic bounds documented on
/// [`AppSettings::plugin_settings`] are enforced.
pub type PluginSettingValues = BTreeMap<String, Value>;

/// Values persisted for the declarative settings of every plugin, keyed by
/// plugin id.
pub type PluginSettings = BTreeMap<String, PluginSettingValues>;

/// Smallest restored window dimension, in physical pixels.
const WINDOW_SIZE_MIN: u32 = 100;
/// Largest restored window dimension, in physical pixels.
const WINDOW_SIZE_MAX: u32 = 20_000;
/// Bound applied to restored window coordinates, in physical pixels.
const WINDOW_COORD_LIMIT: i32 = 100_000;

/// Physical window rectangle used to restore the main window between launches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WindowBounds {
    /// Horizontal position in physical pixels.
    pub x: i32,
    /// Vertical position in physical pixels.
    pub y: i32,
    /// Width in physical pixels.
    pub width: u32,
    /// Height in physical pixels.
    pub height: u32,
}

impl WindowBounds {
    /// Clamps the rectangle into a range that is safe to feed to the window API.
    pub fn sanitized(self) -> Self {
        Self {
            x: self.x.clamp(-WINDOW_COORD_LIMIT, WINDOW_COORD_LIMIT),
            y: self.y.clamp(-WINDOW_COORD_LIMIT, WINDOW_COORD_LIMIT),
            width: self.width.clamp(WINDOW_SIZE_MIN, WINDOW_SIZE_MAX),
            height: self.height.clamp(WINDOW_SIZE_MIN, WINDOW_SIZE_MAX),
        }
    }
}

/// Everything Orbit persists between launches.
///
/// Mirrors `AppSettings` in `src/types/contract.ts` one to one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    /// Visual theme.
    pub theme: ThemeId,
    /// UI language.
    pub language: LanguageId,
    /// Total planned session length in minutes.
    pub total_min: u32,
    /// Built-in rhythm selection.
    pub rhythm_id: RhythmId,
    /// Numbers used when [`AppSettings::rhythm_id`] is [`RhythmId::Custom`].
    pub custom_rhythm: Rhythm,
    /// Automatically start the next segment when it is a break.
    pub auto_start_breaks: bool,
    /// Automatically start the next segment when it is a focus block.
    pub auto_start_focus: bool,
    /// How to remind the user when a segment completes.
    pub reminder_mode: ReminderMode,
    /// Play the completion chime (rendered by the React shell).
    pub sound: bool,
    /// Launch the app at login (applied by the React shell through the plugin).
    pub launch_at_login: bool,
    /// Keyboard shortcut overrides keyed by action name (`toggle`, `reset`, ...).
    ///
    /// Values are `KeyboardEvent.code` strings. Missing or invalid entries
    /// fall back to the defaults in the React shell.
    pub shortcuts: BTreeMap<String, String>,
    /// Append completed segments to the session history ("data statistics"
    /// switch).
    ///
    /// When `false` the engine keeps counting focused time and still shows
    /// completion notifications, but no [`SessionRecord`] is appended to
    /// `sessions.json`.
    ///
    /// [`SessionRecord`]: crate::history::SessionRecord
    pub record_stats: bool,
    /// Enabled state of every installed plugin, keyed by plugin id.
    ///
    /// The shell adds, removes and flips entries; [`AppSettings::sanitized`]
    /// drops ids that cannot name a plugin and caps the map.
    pub plugins: BTreeMap<String, bool>,
    /// Values chosen for each installed plugin's declarative settings, keyed by
    /// plugin id and then by the setting key.
    ///
    /// Rust validates the settings **schema** declared by a manifest (see
    /// [`crate::plugins::PluginSetting`]) but deliberately does not validate
    /// these values against it: the plugin that declared a setting may no
    /// longer be installed and applying the values is the shell's job.
    /// [`AppSettings::sanitized`] only enforces generic bounds — at most 128
    /// plugin ids, at most 32 values per plugin, valid id / key shapes, and
    /// scalar values (a boolean, a finite number or a string of at most 256
    /// characters). The string bound is intentionally larger than the largest
    /// `text` setting `maxLength`, so free-text user values survive the
    /// round-trip.
    pub plugin_settings: PluginSettings,
    /// Plugin ids whose executable code the user has explicitly trusted, keyed
    /// by plugin id.
    ///
    /// A plugin with a `"code"` block is only executed by
    /// [`crate::plugin_runtime`] when it is both enabled in
    /// [`AppSettings::plugins`] and marked `true` here. Declarative-only plugins
    /// never need trust. [`AppSettings::sanitized`] drops ids that cannot name a
    /// plugin and caps the map at 128 entries.
    pub trusted_plugins: BTreeMap<String, bool>,
    /// Last top level view the user had open.
    pub last_view: ViewId,
    /// Ignored by `update_settings`; persisted through `save_window_bounds`.
    pub window_bounds: Option<WindowBounds>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeId::Sunrise,
            language: LanguageId::Zh,
            total_min: 60,
            rhythm_id: RhythmId::Std,
            custom_rhythm: Rhythm::STANDARD,
            auto_start_breaks: true,
            auto_start_focus: true,
            reminder_mode: ReminderMode::Toast,
            sound: true,
            launch_at_login: false,
            shortcuts: BTreeMap::new(),
            record_stats: true,
            plugins: BTreeMap::new(),
            plugin_settings: PluginSettings::new(),
            trusted_plugins: BTreeMap::new(),
            last_view: ViewId::Timer,
            window_bounds: None,
        }
    }
}

impl AppSettings {
    /// The concrete rhythm described by `rhythmId` + `customRhythm`.
    pub fn effective_rhythm(&self) -> Rhythm {
        match self.rhythm_id {
            RhythmId::Std => Rhythm::STANDARD,
            RhythmId::Deep => Rhythm::DEEP,
            RhythmId::Light => Rhythm::LIGHT,
            RhythmId::Custom => self.custom_rhythm,
        }
    }

    /// Rewrites every field into its documented range.
    ///
    /// Enum values are already validated by their lenient deserialiser, so this
    /// only has to deal with numbers, geometry and the plugin maps.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        self.total_min = self.total_min.clamp(TOTAL_MIN_MIN, TOTAL_MIN_MAX);
        self.custom_rhythm.focus_min = self
            .custom_rhythm
            .focus_min
            .clamp(FOCUS_MIN_MIN, FOCUS_MIN_MAX);
        self.custom_rhythm.short_min = self
            .custom_rhythm
            .short_min
            .clamp(SHORT_MIN_MIN, SHORT_MIN_MAX);
        self.custom_rhythm.long_min = self
            .custom_rhythm
            .long_min
            .clamp(LONG_MIN_MIN, LONG_MIN_MAX);
        self.custom_rhythm.every = self.custom_rhythm.every.clamp(EVERY_MIN, EVERY_MAX);
        self.shortcuts = sanitize_shortcuts(std::mem::take(&mut self.shortcuts));
        self.plugins = sanitize_plugin_states(std::mem::take(&mut self.plugins));
        self.plugin_settings = sanitize_plugin_settings(std::mem::take(&mut self.plugin_settings));
        self.trusted_plugins =
            sanitize_trusted_plugin_states(std::mem::take(&mut self.trusted_plugins));
        self.window_bounds = self.window_bounds.map(WindowBounds::sanitized);
        self
    }
}

/// Keeps known actions with valid, unique `KeyboardEvent.code` values.
fn sanitize_shortcuts(bindings: BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut used = BTreeSet::new();
    bindings
        .into_iter()
        .filter(|(action, _)| SHORTCUT_ACTIONS.contains(&action.as_str()))
        .filter(|(_, code)| is_valid_shortcut_code(code))
        .filter(|(_, code)| used.insert(code.clone()))
        .take(MAX_SHORTCUT_BINDINGS)
        .collect()
}

/// Whether `code` is a single-key shortcut accepted by the settings dialog.
fn is_valid_shortcut_code(code: &str) -> bool {
    if matches!(
        code,
        "Space" | "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight"
    ) {
        return true;
    }
    if let Some(letter) = code.strip_prefix("Key") {
        return letter.len() == 1 && letter.as_bytes()[0].is_ascii_uppercase();
    }
    if let Some(digit) = code.strip_prefix("Digit") {
        return digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit();
    }
    if let Some(number) = code.strip_prefix('F') {
        return number
            .parse::<u8>()
            .is_ok_and(|value| (1..=12).contains(&value));
    }
    false
}

/// Drops ids that cannot name a plugin and caps the map at [`MAX_PLUGIN_STATES`]
/// entries.
///
/// A [`BTreeMap`] iterates in sorted key order, so `take` keeps the first ids in
/// sorted order; the boolean values are preserved as-is.
fn sanitize_plugin_states(states: BTreeMap<String, bool>) -> BTreeMap<String, bool> {
    states
        .into_iter()
        .filter(|(id, _)| plugins::is_valid_plugin_id(id))
        .take(MAX_PLUGIN_STATES)
        .collect()
}

/// Drops ids that cannot name a plugin and caps the map at
/// [`MAX_TRUSTED_PLUGIN_STATES`] entries.
///
/// Works exactly like [`sanitize_plugin_states`]; the trust flags are kept as-is.
fn sanitize_trusted_plugin_states(states: BTreeMap<String, bool>) -> BTreeMap<String, bool> {
    states
        .into_iter()
        .filter(|(id, _)| plugins::is_valid_plugin_id(id))
        .take(MAX_TRUSTED_PLUGIN_STATES)
        .collect()
}

/// Drops plugin ids and setting keys that cannot be addressed, caps the maps at
/// [`MAX_PLUGIN_SETTING_IDS`] / [`MAX_PLUGIN_SETTING_VALUES`] entries and keeps
/// only scalar values.
///
/// A [`BTreeMap`] iterates in sorted key order, so `take` keeps the first keys in
/// sorted order; the iteration order is also what makes the persisted JSON
/// deterministic.
fn sanitize_plugin_settings(settings: PluginSettings) -> PluginSettings {
    settings
        .into_iter()
        .filter(|(id, _)| plugins::is_valid_plugin_id(id))
        .take(MAX_PLUGIN_SETTING_IDS)
        .map(|(id, values)| (id, sanitize_plugin_setting_values(values)))
        .collect()
}

/// Sanitises the values of a single plugin; see [`sanitize_plugin_settings`].
fn sanitize_plugin_setting_values(values: PluginSettingValues) -> PluginSettingValues {
    values
        .into_iter()
        .filter(|(key, _)| plugins::is_valid_setting_key(key))
        .filter(|(_, value)| is_persistable_setting_value(value))
        .take(MAX_PLUGIN_SETTING_VALUES)
        .collect()
}

/// `true` when a plugin setting value is within the persisted bounds: a JSON
/// boolean, a finite JSON number, or a string of at most
/// [`MAX_PLUGIN_SETTING_STRING_CHARS`] characters.
///
/// `null`, arrays and objects are dropped because the contract only allows
/// scalar values. The value is **not** compared with the plugin's schema: the
/// plugin may no longer be installed, and applying the values is the shell's
/// job.
fn is_persistable_setting_value(value: &Value) -> bool {
    match value {
        Value::Bool(_) => true,
        Value::Number(number) => number.as_f64().is_some_and(f64::is_finite),
        Value::String(text) => text.chars().count() <= MAX_PLUGIN_SETTING_STRING_CHARS,
        Value::Null | Value::Array(_) | Value::Object(_) => false,
    }
}

/// Loads the settings file.
///
/// Returns the sanitised settings and `true` when no settings file existed yet
/// (the first run). A missing file is replaced by the defaults; a corrupt file
/// is quarantined and the defaults are used.
pub fn load(path: &Path) -> (AppSettings, bool) {
    match store::read_json::<AppSettings>(path) {
        Ok(settings) => (settings.sanitized(), false),
        Err(LoadError::NotFound) => {
            log::info!("no settings file at {}; using defaults", path.display());
            let settings = AppSettings::default();
            if let Err(error) = save(path, &settings) {
                log::warn!("failed to persist default settings: {error}");
            }
            (settings, true)
        }
        Err(error) => {
            log::warn!(
                "failed to load settings from {}: {error}; using defaults",
                path.display()
            );
            (AppSettings::default(), false)
        }
    }
}

/// Writes the settings atomically, sanitising them one final time.
///
/// # Errors
///
/// Returns a human readable message when the file could not be written.
pub fn save(path: &Path, settings: &AppSettings) -> Result<(), String> {
    store::write_json(path, &settings.clone().sanitized())
}

#[cfg(test)]
mod tests {
    use super::{
        AppSettings, LanguageId, PluginSettingValues, PluginSettings, ReminderMode, RhythmId,
        ThemeId, ViewId, WindowBounds,
    };
    use crate::engine::Rhythm;
    use crate::store::TempDir;
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use std::fs;

    #[test]
    fn defaults_match_the_product_specification() {
        let settings = AppSettings::default();
        assert_eq!(settings.theme, ThemeId::Sunrise);
        assert_eq!(settings.language, LanguageId::Zh);
        assert_eq!(settings.total_min, 60);
        assert_eq!(settings.rhythm_id, RhythmId::Std);
        assert_eq!(settings.custom_rhythm, Rhythm::STANDARD);
        assert!(settings.auto_start_breaks);
        assert!(settings.auto_start_focus);
        assert_eq!(settings.reminder_mode, ReminderMode::Toast);
        assert!(settings.sound);
        assert!(!settings.launch_at_login);
        assert!(settings.shortcuts.is_empty());
        assert!(settings.record_stats);
        assert!(settings.plugins.is_empty());
        assert!(settings.plugin_settings.is_empty());
        assert!(settings.trusted_plugins.is_empty());
        assert_eq!(settings.last_view, ViewId::Timer);
        assert_eq!(settings.window_bounds, None);
    }

    #[test]
    fn all_plugins_are_disabled_by_default() {
        let settings = AppSettings::default();
        assert!(
            settings.plugins.values().all(|enabled| !enabled),
            "no plugin may be enabled by default"
        );
        assert!(
            settings.trusted_plugins.values().all(|trusted| !trusted),
            "no plugin code may be trusted by default"
        );
    }

    #[test]
    fn serialises_with_the_contract_field_names() {
        let value =
            serde_json::to_value(AppSettings::default()).expect("settings should serialise");
        let object = value.as_object().expect("settings are a JSON object");
        for key in [
            "theme",
            "language",
            "totalMin",
            "rhythmId",
            "customRhythm",
            "autoStartBreaks",
            "autoStartFocus",
            "reminderMode",
            "sound",
            "launchAtLogin",
            "shortcuts",
            "recordStats",
            "plugins",
            "pluginSettings",
            "trustedPlugins",
            "lastView",
            "windowBounds",
        ] {
            assert!(object.contains_key(key), "missing field {key}");
        }
        assert_eq!(object.len(), 17);
        assert_eq!(object["theme"], json!("sunrise"));
        assert_eq!(object["language"], json!("zh"));
        assert_eq!(object["rhythmId"], json!("std"));
        assert_eq!(object["reminderMode"], json!("toast"));
        assert_eq!(object["recordStats"], json!(true));
        assert_eq!(object["plugins"], json!({}));
        assert_eq!(object["pluginSettings"], json!({}));
        assert_eq!(object["trustedPlugins"], json!({}));
        assert_eq!(object["lastView"], json!("timer"));
        assert_eq!(object["windowBounds"], Value::Null);
        assert_eq!(
            object["customRhythm"],
            json!({ "focusMin": 25, "shortMin": 5, "longMin": 15, "every": 4 })
        );
    }

    #[test]
    fn missing_fields_fall_back_to_the_defaults() {
        let settings: AppSettings = serde_json::from_str("{}").expect("empty object is valid");
        assert_eq!(settings, AppSettings::default());
    }

    #[test]
    fn unknown_enum_values_degrade_to_the_defaults() {
        let raw = json!({
            "theme": "neon",
            "language": "fr",
            "rhythmId": "turbo",
            "lastView": "gallery",
        });
        let settings: AppSettings =
            serde_json::from_value(raw).expect("unknown values must not fail");
        assert_eq!(settings.theme, ThemeId::Sunrise);
        assert_eq!(settings.language, LanguageId::Zh);
        assert_eq!(settings.rhythm_id, RhythmId::Std);
        assert_eq!(settings.last_view, ViewId::Timer);
    }

    #[test]
    fn reminder_mode_defaults_to_toast_and_legacy_notifications_are_ignored() {
        let legacy: AppSettings =
            serde_json::from_str(r#"{"notifications":false}"#).expect("legacy keys are ignored");
        assert_eq!(legacy.reminder_mode, ReminderMode::Toast);
        assert_eq!(legacy, AppSettings::default());

        let raw = json!({ "reminderMode": "enhanced" });
        let parsed: AppSettings = serde_json::from_value(raw).expect("the enhanced mode is valid");
        assert_eq!(parsed.reminder_mode, ReminderMode::Enhanced);

        let unknown: AppSettings =
            serde_json::from_str(r#"{"reminderMode":"explode"}"#).expect("unknown values degrade");
        assert_eq!(unknown.reminder_mode, ReminderMode::Toast);
    }

    #[test]
    fn keyboard_shortcut_overrides_are_validated() {
        let parsed = serde_json::from_str::<AppSettings>(
            r#"{"shortcuts":{"toggle":"KeyQ","reset":"KeyR","viewTimer":"Digit1","bogus":"KeyX","mini":"Escape"}}"#,
        )
        .expect("shortcut overrides should load")
        .sanitized();
        assert_eq!(parsed.shortcuts.len(), 3);
        assert_eq!(parsed.shortcuts["toggle"], "KeyQ");
        assert_eq!(parsed.shortcuts["reset"], "KeyR");
        assert_eq!(parsed.shortcuts["viewTimer"], "Digit1");
        assert!(!parsed.shortcuts.contains_key("bogus"));
        assert!(!parsed.shortcuts.contains_key("mini"));
    }

    #[test]
    fn duplicate_keyboard_shortcut_bindings_are_dropped() {
        let parsed = serde_json::from_str::<AppSettings>(
            r#"{"shortcuts":{"toggle":"KeyR","reset":"KeyR"}}"#,
        )
        .expect("shortcut overrides should load")
        .sanitized();
        assert_eq!(parsed.shortcuts.len(), 1);
    }

    #[test]
    fn removed_ambient_fields_are_ignored() {
        // Settings files written before the ambient fields were trimmed must
        // keep loading; the unknown keys are simply dropped.
        let settings: AppSettings = serde_json::from_str(
            r#"{"ambient":"brown","ambientVolume":0.9,"recordStats":false,"hideToTrayOnClose":true}"#,
        )
        .expect("legacy keys must not fail the load");
        assert!(!settings.record_stats);
        assert_eq!(
            settings,
            AppSettings {
                record_stats: false,
                ..AppSettings::default()
            }
        );
    }

    #[test]
    fn plugins_view_replaces_the_legacy_sounds_view() {
        let settings: AppSettings =
            serde_json::from_str(r#"{"lastView":"plugins"}"#).expect("plugins is a known view");
        assert_eq!(settings.last_view, ViewId::Plugins);
        assert_eq!(
            serde_json::to_value(ViewId::Plugins).unwrap(),
            json!("plugins")
        );
        assert_eq!(ViewId::Plugins.as_str(), "plugins");

        // Settings written before the sounds view became the plugins view must
        // keep loading: the old value degrades to the default.
        let legacy: AppSettings =
            serde_json::from_str(r#"{"lastView":"sounds"}"#).expect("legacy value must not fail");
        assert_eq!(legacy.last_view, ViewId::Timer);
    }

    #[test]
    fn plugin_states_are_sanitised() {
        let mut plugins = BTreeMap::new();
        plugins.insert("com.example.rain".to_string(), true);
        plugins.insert("com.example.dial".to_string(), false);
        plugins.insert(format!("a{}", "a".repeat(63)), true); // exactly 64 chars
        plugins.insert(String::new(), true);
        plugins.insert("Com.Example.Upper".to_string(), true);
        plugins.insert("has space".to_string(), true);
        plugins.insert("rain/noise".to_string(), true);
        plugins.insert("upper/Case".to_string(), true);
        plugins.insert(format!("a{}", "b".repeat(64)), true); // 65 chars
        plugins.insert("com.example.é".to_string(), true);

        let sanitized = AppSettings {
            plugins,
            ..AppSettings::default()
        }
        .sanitized();

        assert_eq!(sanitized.plugins.len(), 3);
        assert_eq!(sanitized.plugins.get("com.example.rain"), Some(&true));
        assert_eq!(sanitized.plugins.get("com.example.dial"), Some(&false));
        assert_eq!(
            sanitized.plugins.get(&format!("a{}", "a".repeat(63))),
            Some(&true)
        );
    }

    #[test]
    fn plugin_states_are_capped_to_the_first_sorted_entries() {
        let plugins: BTreeMap<String, bool> = (0..130)
            .map(|index| (format!("plugin-{index:04}"), index % 2 == 0))
            .collect();
        let sanitized = AppSettings {
            plugins,
            ..AppSettings::default()
        }
        .sanitized();

        assert_eq!(sanitized.plugins.len(), 128);
        assert_eq!(sanitized.plugins.get("plugin-0000"), Some(&true));
        assert_eq!(sanitized.plugins.get("plugin-0001"), Some(&false));
        assert_eq!(sanitized.plugins.get("plugin-0127"), Some(&false));
        assert!(!sanitized.plugins.contains_key("plugin-0128"));
        assert!(!sanitized.plugins.contains_key("plugin-0129"));
    }

    #[test]
    fn trusted_plugins_are_sanitised_and_capped() {
        let mut trusted = BTreeMap::new();
        trusted.insert("com.example.rain".to_string(), true);
        trusted.insert("com.example.dial".to_string(), false);
        trusted.insert(String::new(), true);
        trusted.insert("Com.Example.Upper".to_string(), true);
        trusted.insert("has space".to_string(), true);
        trusted.insert(format!("a{}", "b".repeat(64)), true); // 65 chars
        let sanitized = AppSettings {
            trusted_plugins: trusted,
            ..AppSettings::default()
        }
        .sanitized();
        assert_eq!(
            sanitized.trusted_plugins,
            BTreeMap::from([
                ("com.example.dial".to_string(), false),
                ("com.example.rain".to_string(), true),
            ])
        );

        let capped: BTreeMap<String, bool> = (0..130)
            .map(|index| (format!("plugin-{index:04}"), index % 2 == 0))
            .collect();
        let sanitized = AppSettings {
            trusted_plugins: capped,
            ..AppSettings::default()
        }
        .sanitized();
        assert_eq!(sanitized.trusted_plugins.len(), 128);
        assert_eq!(sanitized.trusted_plugins.get("plugin-0000"), Some(&true));
        assert_eq!(sanitized.trusted_plugins.get("plugin-0127"), Some(&false));
        assert!(!sanitized.trusted_plugins.contains_key("plugin-0128"));
    }

    #[test]
    fn trusted_plugins_roundtrip_through_the_settings_file() {
        let directory = TempDir::new("settings-trusted-roundtrip");
        let path = directory.path().join("settings.json");
        let settings = AppSettings {
            trusted_plugins: BTreeMap::from([
                ("com.example.js".to_string(), true),
                ("com.example.script".to_string(), false),
            ]),
            ..AppSettings::default()
        };
        super::save(&path, &settings).expect("save should succeed");
        let text = fs::read_to_string(&path).expect("the settings file should be readable");
        let raw: Value = serde_json::from_str(&text).expect("the settings file should be JSON");
        assert_eq!(
            raw["trustedPlugins"],
            json!({
                "com.example.js": true,
                "com.example.script": false,
            })
        );
        let (loaded, first_run) = super::load(&path);
        assert!(!first_run);
        assert_eq!(loaded, settings);
    }

    #[test]
    fn sanitising_clamps_every_numeric_field() {
        let low = AppSettings {
            total_min: 0,
            custom_rhythm: Rhythm {
                focus_min: 0,
                short_min: 0,
                long_min: 0,
                every: 0,
            },
            ..AppSettings::default()
        };
        let sanitized = low.sanitized();
        assert_eq!(sanitized.total_min, 5);
        assert_eq!(sanitized.custom_rhythm.focus_min, 1);
        assert_eq!(sanitized.custom_rhythm.short_min, 1);
        assert_eq!(sanitized.custom_rhythm.long_min, 1);
        assert_eq!(sanitized.custom_rhythm.every, 1);

        let high = AppSettings {
            total_min: 100_000,
            custom_rhythm: Rhythm {
                focus_min: 500,
                short_min: 500,
                long_min: 500,
                every: 500,
            },
            ..AppSettings::default()
        };
        let sanitized = high.sanitized();
        assert_eq!(sanitized.total_min, 480);
        assert_eq!(sanitized.custom_rhythm.focus_min, 180);
        assert_eq!(sanitized.custom_rhythm.short_min, 60);
        assert_eq!(sanitized.custom_rhythm.long_min, 120);
        assert_eq!(sanitized.custom_rhythm.every, 12);
    }

    #[test]
    fn window_bounds_are_sanitised() {
        let bounds = WindowBounds {
            x: -1_000_000,
            y: 1_000_000,
            width: 0,
            height: 1_000_000,
        }
        .sanitized();
        assert_eq!(bounds.x, -100_000);
        assert_eq!(bounds.y, 100_000);
        assert_eq!(bounds.width, 100);
        assert_eq!(bounds.height, 20_000);
    }

    #[test]
    fn effective_rhythm_matches_the_selected_preset() {
        let mut settings = AppSettings::default();
        assert_eq!(settings.effective_rhythm(), Rhythm::STANDARD);
        settings.rhythm_id = RhythmId::Deep;
        assert_eq!(settings.effective_rhythm(), Rhythm::DEEP);
        settings.rhythm_id = RhythmId::Light;
        assert_eq!(settings.effective_rhythm(), Rhythm::LIGHT);
        let custom = Rhythm {
            focus_min: 33,
            short_min: 7,
            long_min: 21,
            every: 2,
        };
        settings.rhythm_id = RhythmId::Custom;
        settings.custom_rhythm = custom;
        assert_eq!(settings.effective_rhythm(), custom);
    }

    #[test]
    fn first_run_is_reported_and_defaults_are_persisted() {
        let directory = TempDir::new("settings-first-run");
        let path = directory.path().join("settings.json");
        assert!(!path.exists());

        let (settings, first_run) = super::load(&path);
        assert!(first_run);
        assert_eq!(settings, AppSettings::default());
        assert!(path.exists(), "the defaults should be written on first run");

        let (loaded, first_run) = super::load(&path);
        assert!(!first_run);
        assert_eq!(loaded, settings);
    }

    #[test]
    fn corrupt_settings_are_quarantined_and_defaults_are_used() {
        let directory = TempDir::new("settings-corrupt");
        let path = directory.path().join("settings.json");
        fs::write(&path, b"definitely not json").expect("fixture should be writable");

        let (settings, first_run) = super::load(&path);
        assert!(!first_run);
        assert_eq!(settings, AppSettings::default());
        assert!(!path.exists(), "the corrupt file should be moved aside");

        let backups = fs::read_dir(directory.path())
            .expect("directory should be readable")
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("settings.json.corrupt-")
            })
            .count();
        assert_eq!(backups, 1);
    }

    #[test]
    fn values_out_of_range_are_clamped_on_load() {
        let directory = TempDir::new("settings-clamp-load");
        let path = directory.path().join("settings.json");
        let raw = json!({
            "totalMin": 1,
            "customRhythm": { "focusMin": 0, "shortMin": 900, "longMin": 0, "every": 99 },
        });
        fs::write(
            &path,
            serde_json::to_vec(&raw).expect("fixture should serialise"),
        )
        .expect("fixture should be writable");

        let (settings, first_run) = super::load(&path);
        assert!(!first_run);
        assert_eq!(settings.total_min, 5);
        assert_eq!(settings.custom_rhythm.focus_min, 1);
        assert_eq!(settings.custom_rhythm.short_min, 60);
        assert_eq!(settings.custom_rhythm.long_min, 1);
        assert_eq!(settings.custom_rhythm.every, 12);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let directory = TempDir::new("settings-roundtrip");
        let path = directory.path().join("settings.json");
        let mut plugins = BTreeMap::new();
        plugins.insert("com.example.rain".to_string(), true);
        plugins.insert("com.example.dial".to_string(), false);
        let settings = AppSettings {
            total_min: 90,
            language: LanguageId::En,
            record_stats: false,
            last_view: ViewId::Plugins,
            plugins,
            window_bounds: Some(WindowBounds {
                x: 120,
                y: 80,
                width: 860,
                height: 680,
            }),
            ..AppSettings::default()
        };

        super::save(&path, &settings).expect("save should succeed");
        let (loaded, first_run) = super::load(&path);
        assert!(!first_run);
        assert_eq!(loaded, settings);
    }

    #[test]
    fn plugin_settings_are_sanitised() {
        let mut values = BTreeMap::new();
        values.insert("noise".to_string(), json!("pink"));
        values.insert("volume".to_string(), json!(55));
        values.insert("soft".to_string(), json!(true));
        values.insert("max_string".to_string(), json!("y".repeat(256)));
        values.insert("Noise".to_string(), json!("white"));
        values.insert("has space".to_string(), json!(1));
        values.insert("noise!".to_string(), json!(1));
        values.insert(String::new(), json!(1));
        values.insert("a".repeat(33), json!(1));
        values.insert("null".to_string(), Value::Null);
        values.insert("array".to_string(), json!([1, 2]));
        values.insert("object".to_string(), json!({ "a": 1 }));
        values.insert("long_string".to_string(), json!("x".repeat(257)));

        let mut plugin_settings = PluginSettings::new();
        plugin_settings.insert("orbit.white-noise".to_string(), values);
        plugin_settings.insert("Com.Example.Upper".to_string(), BTreeMap::new());
        plugin_settings.insert(String::new(), BTreeMap::new());
        plugin_settings.insert("has space".to_string(), BTreeMap::new());
        plugin_settings.insert("com.example.é".to_string(), BTreeMap::new());
        plugin_settings.insert(
            format!("a{}", "b".repeat(64)), // 65 characters
            BTreeMap::new(),
        );

        let sanitized = AppSettings {
            plugin_settings,
            ..AppSettings::default()
        }
        .sanitized();

        assert_eq!(sanitized.plugin_settings.len(), 1);
        let stored = sanitized
            .plugin_settings
            .get("orbit.white-noise")
            .expect("the valid plugin id should be kept");
        assert_eq!(
            stored,
            &BTreeMap::from([
                ("max_string".to_string(), json!("y".repeat(256))),
                ("noise".to_string(), json!("pink")),
                ("soft".to_string(), json!(true)),
                ("volume".to_string(), json!(55)),
            ]),
            "invalid keys and non-scalar values must be dropped"
        );
    }

    #[test]
    fn text_setting_values_survive_a_settings_file_roundtrip() {
        // The largest allowed `text` setting (`maxLength: 200`) may contain any
        // user characters, including non-ASCII ones; none of them may be
        // silently dropped by the generic plugin-setting bounds.
        let text_200 = "关".repeat(200);
        let multiline = "第一行\n第二行 — quote \"quoted\" \\ backslash".to_string();
        let values = BTreeMap::from([
            ("dialogue".to_string(), json!(text_200.as_str())),
            ("quote".to_string(), json!(multiline.as_str())),
        ]);
        let settings = AppSettings {
            plugin_settings: PluginSettings::from([(
                "com.example.text".to_string(),
                values.clone(),
            )]),
            ..AppSettings::default()
        };
        let directory = TempDir::new("settings-text-roundtrip");
        let path = directory.path().join("settings.json");
        super::save(&path, &settings).expect("save should succeed");

        let (loaded, first_run) = super::load(&path);
        assert!(!first_run);
        let stored = loaded
            .plugin_settings
            .get("com.example.text")
            .expect("the plugin values should survive the round-trip");
        assert_eq!(stored, &values);
        assert_eq!(
            stored.get("dialogue").and_then(Value::as_str),
            Some(text_200.as_str())
        );
        assert_eq!(
            stored.get("quote").and_then(Value::as_str),
            Some(multiline.as_str())
        );
    }

    #[test]
    fn plugin_settings_are_capped_to_the_first_sorted_entries() {
        let mut values = PluginSettingValues::new();
        for index in 0..40 {
            values.insert(format!("setting-{index:02}"), json!(index));
        }
        let plugin_settings: PluginSettings = (0..130)
            .map(|index| (format!("plugin-{index:04}"), values.clone()))
            .collect();

        let sanitized = AppSettings {
            plugin_settings,
            ..AppSettings::default()
        }
        .sanitized();

        assert_eq!(sanitized.plugin_settings.len(), 128);
        assert!(sanitized.plugin_settings.contains_key("plugin-0000"));
        assert!(sanitized.plugin_settings.contains_key("plugin-0127"));
        assert!(!sanitized.plugin_settings.contains_key("plugin-0128"));
        assert!(!sanitized.plugin_settings.contains_key("plugin-0129"));

        let stored = sanitized
            .plugin_settings
            .get("plugin-0000")
            .expect("the first plugin should be kept");
        assert_eq!(stored.len(), 32);
        assert!(stored.contains_key("setting-00"));
        assert!(stored.contains_key("setting-31"));
        assert!(!stored.contains_key("setting-32"));

        // The BTreeMap order makes the persisted document deterministic.
        let reserialised: Vec<&String> = sanitized.plugin_settings.keys().collect();
        let mut sorted = reserialised.clone();
        sorted.sort();
        assert_eq!(reserialised, sorted);
    }

    #[test]
    fn plugin_settings_roundtrip_through_the_settings_file() {
        let directory = TempDir::new("settings-plugin-roundtrip");
        let path = directory.path().join("settings.json");

        let mut values = PluginSettingValues::new();
        values.insert("noise".to_string(), json!("pink"));
        values.insert("volume".to_string(), json!(55));
        values.insert("soft".to_string(), json!(true));
        let mut plugin_settings = PluginSettings::new();
        plugin_settings.insert("orbit.white-noise".to_string(), values);
        plugin_settings.insert(
            "example.rain-noise".to_string(),
            BTreeMap::from([("volume".to_string(), json!(30))]),
        );

        let settings = AppSettings {
            plugin_settings,
            ..AppSettings::default()
        };
        super::save(&path, &settings).expect("save should succeed");

        let text = fs::read_to_string(&path).expect("the settings file should be readable");
        let raw: Value = serde_json::from_str(&text).expect("the settings file should be JSON");
        assert_eq!(
            raw["pluginSettings"],
            json!({
                "example.rain-noise": { "volume": 30 },
                "orbit.white-noise": { "noise": "pink", "volume": 55, "soft": true },
            })
        );
        assert!(
            text.find("example.rain-noise") < text.find("orbit.white-noise"),
            "plugin ids must be persisted in sorted order"
        );

        let (loaded, first_run) = super::load(&path);
        assert!(!first_run);
        assert_eq!(loaded.plugin_settings, settings.plugin_settings);
    }

    #[test]
    fn legacy_settings_file_without_plugin_settings_loads_with_defaults() {
        let directory = TempDir::new("settings-legacy-plugin-settings");
        let path = directory.path().join("settings.json");
        fs::write(
            &path,
            br#"{ "theme": "midnight", "totalMin": 30, "plugins": { "orbit.white-noise": true } }"#,
        )
        .expect("fixture should be writable");

        let (settings, first_run) = super::load(&path);
        assert!(!first_run);
        assert_eq!(settings.theme, ThemeId::Midnight);
        assert_eq!(settings.total_min, 30);
        assert!(settings.plugin_settings.is_empty());
    }
}
