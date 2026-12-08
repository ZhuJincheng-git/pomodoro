/** Typed wrappers around the Rust commands. */
import { invoke } from '@tauri-apps/api/core';

import { COMMANDS } from '@/types/contract';
import type {
  AppSettings,
  BootstrapPayload,
  PluginEntry,
  SessionRecord,
  StorageInfo,
  TimerSnapshot,
  WindowBounds,
} from '@/types/contract';

/** Raised for any failed invoke so callers can show a translated message. */
export class IpcError extends Error {
  constructor(
    public readonly command: string,
    cause: unknown,
  ) {
    super(typeof cause === 'string' ? cause : `Command "${command}" failed`);
    this.name = 'IpcError';
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    // The Rust side already logs the technical error; keep a breadcrumb here as
    // well so it shows up in the bundled log file on user machines.
    console.error(`[ipc] ${command} failed`, cause);
    throw new IpcError(command, cause);
  }
}

export const ipc = {
  bootstrap: () => call<BootstrapPayload>(COMMANDS.bootstrap),

  timerSnapshot: () => call<TimerSnapshot>(COMMANDS.timerSnapshot),
  startTimer: () => call<TimerSnapshot>(COMMANDS.timerStart),
  pauseTimer: () => call<TimerSnapshot>(COMMANDS.timerPause),
  toggleTimer: () => call<TimerSnapshot>(COMMANDS.timerToggle),
  resetTimer: () => call<TimerSnapshot>(COMMANDS.timerReset),
  nextSegment: () => call<TimerSnapshot>(COMMANDS.timerNext),
  prevSegment: () => call<TimerSnapshot>(COMMANDS.timerPrev),
  selectSegment: (index: number) => call<TimerSnapshot>(COMMANDS.timerSelect, { index }),

  updateSettings: (settings: AppSettings) =>
    call<AppSettings>(COMMANDS.updateSettings, { settings }),
  saveWindowBounds: (bounds: WindowBounds) => call<void>(COMMANDS.saveWindowBounds, { bounds }),

  historyList: () => call<SessionRecord[]>(COMMANDS.historyList),
  historyClear: () => call<void>(COMMANDS.historyClear),
  exportSessionsCsv: (path: string) => call<number>(COMMANDS.exportSessionsCsv, { path }),

  pluginsList: () => call<PluginEntry[]>(COMMANDS.pluginsList),
  openPluginsDir: () => call<void>(COMMANDS.openPluginsDir),

  // Executable plugins. Rust owns the plugin id validation and the storage
  // bounds; the wrappers stay intentionally thin.
  pluginCode: (id: string) => call<string>(COMMANDS.pluginCode, { id }),
  pluginStorageGet: (id: string, key: string) =>
    call<string | null>(COMMANDS.pluginStorageGet, { id, key }),
  pluginStorageSet: (id: string, key: string, value: string) =>
    call<void>(COMMANDS.pluginStorageSet, { id, key, value }),
  pluginStorageDelete: (id: string, key: string) =>
    call<void>(COMMANDS.pluginStorageDelete, { id, key }),
  /** Storage keys of one plugin. */
  pluginStorageList: (id: string) => call<string[]>(COMMANDS.pluginStorageList, { id }),
  pluginStorageClear: (id: string) => call<void>(COMMANDS.pluginStorageClear, { id }),

  /// User-data folder (portable / custom / default).
  storageInfo: () => call<StorageInfo>(COMMANDS.storageInfo),
  setDataDir: (path: string) => call<void>(COMMANDS.setDataDir, { path }),
  resetDataDir: () => call<void>(COMMANDS.resetDataDir),
  openDataDir: () => call<void>(COMMANDS.openDataDir),
  restartApp: () => call<void>(COMMANDS.restartApp),
  showCelebration: (preset: string) => call<void>(COMMANDS.showCelebration, { preset }),
};
