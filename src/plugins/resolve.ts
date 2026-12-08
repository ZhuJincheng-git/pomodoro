/**
 * Pure resolution helpers: which plugin is currently providing the ambient
 * sound, and which (if any) dial palette should be applied.
 *
 * Only one plugin of each kind can be active at a time; `pluginTogglePatch`
 * enforces that when the user flips a switch. User settings values are merged
 * with the plugin schema here so both the audio engine and the CSS variables
 * always receive validated data.
 */
import { WHITE_NOISE_PLUGIN_ID } from '@/lib/constants';
import { BUILTIN_WHITE_NOISE_AMBIENT, BUILTIN_WHITE_NOISE_SETTINGS } from '@/plugins/builtin';
import {
  ambientFromConfig,
  dialFromConfig,
  resolvePluginConfig,
  type PluginConfig,
} from '@/plugins/config';
import type { AppSettings, NoiseKind, PluginDial, PluginEntry } from '@/types/contract';

export interface ActiveAmbient {
  /** Plugin id providing the sound (built-in white noise included). */
  sourceId: string;
  noise: NoiseKind;
  volume: number;
}

function storedConfig(settings: AppSettings, pluginId: string): PluginConfig | undefined {
  return settings.pluginSettings[pluginId];
}

/** `null` when no ambient plugin is enabled. */
export function resolveAmbient(
  settings: AppSettings,
  installed: PluginEntry[],
): ActiveAmbient | null {
  if (settings.plugins[WHITE_NOISE_PLUGIN_ID] === true) {
    const config = resolvePluginConfig(
      BUILTIN_WHITE_NOISE_SETTINGS,
      storedConfig(settings, WHITE_NOISE_PLUGIN_ID),
    );
    const ambient = ambientFromConfig(BUILTIN_WHITE_NOISE_AMBIENT, config);
    return { sourceId: WHITE_NOISE_PLUGIN_ID, ...ambient };
  }

  const enabled = installed
    .filter((plugin) => plugin.kind === 'ambient' && plugin.ambient !== null)
    .filter((plugin) => settings.plugins[plugin.id] === true)
    .sort((left, right) => left.id.localeCompare(right.id))[0];

  if (enabled?.ambient) {
    const config = resolvePluginConfig(enabled.settings ?? [], storedConfig(settings, enabled.id));
    const ambient = ambientFromConfig(enabled.ambient, config);
    return { sourceId: enabled.id, ...ambient };
  }
  return null;
}

export interface ActiveDial {
  sourceId: string;
  palette: PluginDial;
}

/** `null` when no dial plugin is enabled (the theme colours are used). */
export function resolveDial(settings: AppSettings, installed: PluginEntry[]): ActiveDial | null {
  const enabled = installed
    .filter((plugin) => plugin.kind === 'dial' && plugin.dial !== null)
    .filter((plugin) => settings.plugins[plugin.id] === true)
    .sort((left, right) => left.id.localeCompare(right.id))[0];

  if (enabled?.dial) {
    const config = resolvePluginConfig(enabled.settings ?? [], storedConfig(settings, enabled.id));
    return { sourceId: enabled.id, palette: dialFromConfig(enabled.dial, config) };
  }
  return null;
}
