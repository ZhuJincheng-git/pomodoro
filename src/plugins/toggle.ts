/** Pure settings patch used when a plugin switch is flipped. */
import { WHITE_NOISE_PLUGIN_ID } from '@/lib/constants';
import type { AppSettings, PluginEntry, PluginKind } from '@/types/contract';

/**
 * Enabling a plugin disables every other plugin of the same kind, so at most one
 * ambient provider and one dial palette are ever active. Enabling the built-in
 * white noise plugin also leaves "off" behind so sound actually starts.
 */
export function pluginTogglePatch(
  settings: AppSettings,
  installed: PluginEntry[],
  id: string,
  enabled: boolean,
): Partial<AppSettings> {
  const plugins: Record<string, boolean> = { ...settings.plugins, [id]: enabled };

  if (enabled) {
    const kind: PluginKind | undefined =
      id === WHITE_NOISE_PLUGIN_ID ? 'ambient' : installed.find((plugin) => plugin.id === id)?.kind;

    // Only ambient providers and dial palettes are mutually exclusive; utility
    // plugins (camera snapshots, integrations...) run side by side.
    if (kind === 'ambient' || kind === 'dial') {
      const sameKindIds = [
        ...(kind === 'ambient' ? [WHITE_NOISE_PLUGIN_ID] : []),
        ...installed.filter((plugin) => plugin.kind === kind).map((plugin) => plugin.id),
      ];
      for (const otherId of sameKindIds) {
        if (otherId !== id) {
          plugins[otherId] = false;
        }
      }
    }
  }

  return { plugins };
}
