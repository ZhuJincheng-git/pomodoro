/** Completed sessions, mirrored from the Rust history store. */
import { ipc } from '@/api/ipc';
import { createStore } from '@/store/createStore';
import type { SessionRecord } from '@/types/contract';

export interface HistoryState {
  sessions: SessionRecord[];
  loading: boolean;
}

export const historyStore = createStore<HistoryState>({ sessions: [], loading: false });

export function setSessions(sessions: SessionRecord[]): void {
  historyStore.set({ sessions, loading: false });
}

export async function refreshHistory(): Promise<void> {
  historyStore.set((state) => ({ ...state, loading: true }));
  try {
    const sessions = await ipc.historyList();
    setSessions(sessions);
  } catch (error) {
    historyStore.set((state) => ({ ...state, loading: false }));
    throw error;
  }
}

export async function clearHistory(): Promise<void> {
  await ipc.historyClear();
  setSessions([]);
}

export function exportSessionsCsv(path: string): Promise<number> {
  return ipc.exportSessionsCsv(path);
}
