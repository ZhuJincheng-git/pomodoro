/** Installed third-party plugin manifests, mirrored from the Rust core. */
import { ipc } from '@/api/ipc';
import { createStore } from '@/store/createStore';
import type { PluginEntry } from '@/types/contract';

export interface PluginsState {
  installed: PluginEntry[];
  loaded: boolean;
}

export const pluginsStore = createStore<PluginsState>({ installed: [], loaded: false });

export function setInstalledPlugins(installed: PluginEntry[]): void {
  pluginsStore.set({ installed, loaded: true });
}

/** Read the plugin manifests from the config folder. Failures are non-fatal. */
export async function refreshPlugins(): Promise<void> {
  try {
    const installed = await ipc.pluginsList();
    setInstalledPlugins(installed);
  } catch (error) {
    console.warn('[plugins] could not read the plugin folder', error);
    setInstalledPlugins([]);
  }
}
