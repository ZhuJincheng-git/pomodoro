/**
 * Native plugin wrappers: notifications, autostart and the save dialog.
 *
 * Keeping the `@tauri-apps/plugin-*` imports inside the API layer means the
 * React tree only ever talks to `@/api/*`, which keeps views testable in jsdom
 * and the dependency direction one-way (see docs/ARCHITECTURE.md §8).
 */
import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';
import { open, save } from '@tauri-apps/plugin-dialog';
import { isPermissionGranted, requestPermission } from '@tauri-apps/plugin-notification';

/** Make sure the OS notification permission is granted, asking if needed. */
export async function ensureNotificationPermission(): Promise<boolean> {
  if (await isPermissionGranted()) {
    return true;
  }
  const permission = await requestPermission();
  return permission === 'granted';
}

/** Whether Orbit is currently registered as a login item. */
export function isAutostartEnabled(): Promise<boolean> {
  return isEnabled();
}

/** Register (or unregister) the app in the operating system's login items. */
export async function setAutostart(enabled: boolean): Promise<void> {
  if (enabled) {
    await enable();
  } else {
    await disable();
  }
}

/** Let the user choose a folder for settings, history and plugins. */
export function chooseDataDir(title: string, defaultPath?: string): Promise<string | null> {
  return open({
    title,
    defaultPath,
    directory: true,
    multiple: false,
  }).then((selection) => (typeof selection === 'string' ? selection : null));
}

/** Show the native save dialog for the history CSV export. */
export function chooseCsvPath(title: string): Promise<string | null> {
  return save({
    title,
    defaultPath: 'orbit-history.csv',
    filters: [{ name: 'CSV', extensions: ['csv'] }],
  });
}
