/**
 * Pure qualification check for the executable plugin host.
 *
 * A JavaScript plugin may run only when all three conditions hold: the user
 * enabled it, the user explicitly trusted its code, and the manifest actually
 * declares a `javascript` runtime. Declarative-only plugins and executable
 * (process) plugins are handled elsewhere and are never started as workers.
 */
import type { AppSettings, PluginEntry } from '@/types/contract';

export function pluginHostQualifies(plugin: PluginEntry, settings: AppSettings): boolean {
  return (
    plugin.code?.runtime === 'javascript' &&
    settings.plugins[plugin.id] === true &&
    settings.trustedPlugins[plugin.id] === true
  );
}
