/**
 * Trust rules for executable plugins.
 *
 * Plugin manifests are data, but a plugin may also ship code (`code`). The
 * shell only starts that code after the user has explicitly trusted the plugin
 * through the security warning. Built-in plugins are trusted by definition, and
 * declarative-only plugins never need a warning.
 */
import type { AppSettings, PluginCode } from '@/types/contract';

/** The subset of a plugin needed to decide whether a trust prompt is required. */
export interface TrustablePlugin {
  id: string;
  builtin: boolean;
  code: PluginCode | null;
}

/**
 * `true` when enabling this plugin executes third-party code that the user has
 * not approved yet. Only such plugins show the security warning.
 */
export function needsTrust(
  plugin: TrustablePlugin,
  settings: Pick<AppSettings, 'trustedPlugins'>,
): boolean {
  return plugin.code !== null && !plugin.builtin && settings.trustedPlugins[plugin.id] !== true;
}

/** `true` for third-party plugins that ship executable code (the "CODE" badge). */
export function isExecutable(plugin: TrustablePlugin): boolean {
  return plugin.code !== null && !plugin.builtin;
}
