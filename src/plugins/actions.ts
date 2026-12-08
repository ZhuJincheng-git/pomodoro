/** Side effects of the plugins view: toggling and opening the plugin folder. */
import { ipc } from '@/api/ipc';
import { toastMessage } from '@/lib/actions';
import { patchSettings, settingsStore } from '@/store/settings';
import { pluginsStore } from '@/store/plugins';
import { pluginTogglePatch } from '@/plugins/toggle';

/** Enable or disable a plugin, persisting the exclusive enable map. */
export async function togglePlugin(id: string, enabled: boolean): Promise<void> {
  const settings = settingsStore.get().settings;
  if (!settings) {
    return;
  }
  const installed = pluginsStore.get().installed;
  try {
    await patchSettings(pluginTogglePatch(settings, installed, id, enabled));
  } catch (error) {
    console.error('[plugins] could not update plugin state', error);
    toastMessage('toast.settingsFailed', undefined, 'error');
  }
}

/**
 * Record explicit trust for an executable plugin and enable it in one atomic
 * settings write, after the user confirmed the security warning.
 */
export async function enableTrustedPlugin(id: string): Promise<void> {
  const settings = settingsStore.get().settings;
  if (!settings) {
    return;
  }
  const installed = pluginsStore.get().installed;
  try {
    await patchSettings({
      ...pluginTogglePatch(settings, installed, id, true),
      trustedPlugins: { ...settings.trustedPlugins, [id]: true },
    });
  } catch (error) {
    console.error('[plugins] could not enable the executable plugin', error);
    toastMessage('toast.settingsFailed', undefined, 'error');
  }
}

/** Open the user plugin folder in the OS file manager. */
export async function openPluginsFolder(): Promise<void> {
  try {
    await ipc.openPluginsDir();
  } catch (error) {
    console.error('[plugins] could not open the plugin folder', error);
    toastMessage('plugins.openFailed', undefined, 'error');
  }
}
