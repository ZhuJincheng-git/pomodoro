/** Persisted application settings, mirrored from the Rust core. */
import { ipc } from '@/api/ipc';
import { createStore } from '@/store/createStore';
import type { AppSettings } from '@/types/contract';

export interface SettingsState {
  settings: AppSettings | null;
  /** True while a `update_settings` round-trip is in flight. */
  pending: boolean;
}

export const settingsStore = createStore<SettingsState>({ settings: null, pending: false });

/** Sequence number so that out-of-order responses cannot clobber newer edits. */
let writeSequence = 0;

export function setSettings(settings: AppSettings): void {
  settingsStore.set({ settings, pending: false });
}

/**
 * Optimistically apply a patch, persist it through Rust and roll back if the
 * command fails. Returns the effective (sanitised) settings from Rust.
 */
export async function patchSettings(patch: Partial<AppSettings>): Promise<AppSettings> {
  const current = settingsStore.get().settings;
  if (!current) {
    throw new Error('Settings are not loaded yet');
  }

  const sequence = ++writeSequence;
  const optimistic: AppSettings = { ...current, ...patch };
  settingsStore.set({ settings: optimistic, pending: true });

  try {
    const effective = await ipc.updateSettings(optimistic);
    if (sequence === writeSequence) {
      settingsStore.set({ settings: effective, pending: false });
    }
    return effective;
  } catch (error) {
    if (sequence === writeSequence) {
      settingsStore.set({ settings: current, pending: false });
    }
    throw error;
  }
}
