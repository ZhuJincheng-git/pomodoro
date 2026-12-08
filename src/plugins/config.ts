/**
 * Pure helpers for per-plugin settings.
 *
 * The manifest describes each setting (`PluginSetting`); the user's values live
 * in `AppSettings.pluginSettings`. This module merges the two, applies the
 * schema defaults and clamps values so the rest of the shell can trust them.
 */
import type {
  PluginAmbient,
  PluginDial,
  PluginSetting,
  PluginSettingValue,
} from '@/types/contract';

/** Stored values for one plugin (`key` → primitive). */
export type PluginConfig = Record<string, PluginSettingValue>;

const HEX_COLOUR = /^#(?:[0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i;

/** Whether a value is a valid CSS hex colour understood by the plugin runtime. */
export function isHexColour(value: unknown): value is string {
  return typeof value === 'string' && HEX_COLOUR.test(value);
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

/** Normalise one stored value against its setting schema (falling back to the default). */
export function sanitiseSettingValue(
  setting: PluginSetting,
  value: PluginSettingValue | undefined,
): PluginSettingValue {
  switch (setting.type) {
    case 'select':
    case 'dropdown':
      if (typeof value === 'string' && setting.options.some((option) => option.value === value)) {
        return value;
      }
      return setting.default;
    case 'number':
      if (typeof value !== 'number' || !Number.isFinite(value)) {
        return setting.default;
      }
      return clamp(value, setting.min, setting.max);
    case 'toggle':
      return typeof value === 'boolean' ? value : setting.default;
    case 'text':
      return typeof value === 'string'
        ? value.slice(0, Math.max(0, setting.maxLength))
        : setting.default;
    case 'color':
      return isHexColour(value) ? value : setting.default;
    case 'image':
      if (typeof value === 'string' && setting.options.some((option) => option.value === value)) {
        return value;
      }
      return setting.default;
  }
}

/**
 * Merge a plugin's schema with its stored values.
 *
 * Unknown stored keys are ignored and missing values fall back to the schema
 * default, so adding a setting to a plugin never breaks existing settings files.
 */
export function resolvePluginConfig(
  settings: PluginSetting[],
  stored: PluginConfig | undefined,
): PluginConfig {
  const config: PluginConfig = {};
  for (const setting of settings) {
    config[setting.key] = sanitiseSettingValue(setting, stored?.[setting.key]);
  }
  return config;
}

/** Effective ambient setup for a plugin, honouring user values when present. */
export function ambientFromConfig(fallback: PluginAmbient, config: PluginConfig): PluginAmbient {
  const noise = config.noise;
  const volume = config.volume;
  return {
    noise: noise === 'white' || noise === 'pink' || noise === 'brown' ? noise : fallback.noise,
    volume:
      typeof volume === 'number' && Number.isFinite(volume)
        ? clamp(volume / 100, 0, 1)
        : fallback.volume,
  };
}

/** Effective dial palette: the manifest palette with user colour overrides applied. */
export function dialFromConfig(fallback: PluginDial, config: PluginConfig): PluginDial {
  const pick = (key: keyof PluginDial, value: PluginSettingValue | undefined): string =>
    isHexColour(value) ? value.toLowerCase() : fallback[key];
  return {
    progress: pick('progress', config.progress),
    break: pick('break', config.break),
    track: pick('track', config.track),
    ink: pick('ink', config.ink),
    background: pick('background', config.background),
  };
}
