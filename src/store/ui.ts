/** Shared UI state that is not persisted (dialogs, mode flags, toasts). */
import { createStore } from '@/store/createStore';
import type { ViewId } from '@/types/contract';

export type ToastTone = 'info' | 'success' | 'error';

export interface Toast {
  id: number;
  message: string;
  tone: ToastTone;
}

export interface UiState {
  view: ViewId;
  mini: boolean;
  fullscreen: boolean;
  /** Plugin id whose settings dialog is open, or `null`. */
  pluginSettingsId: string | null;
  /** Whether the keyboard-shortcut settings dialog is open. */
  shortcutsOpen: boolean;
  /** Flip to true once the shell is fully bootstrapped. */
  ready: boolean;
  /** Fatal bootstrap error message (already translated). */
  error: string | null;
  toasts: Toast[];
}

export const uiStore = createStore<UiState>({
  view: 'timer',
  mini: false,
  fullscreen: false,
  pluginSettingsId: null,
  shortcutsOpen: false,
  ready: false,
  error: null,
  toasts: [],
});

let toastId = 0;
const toastTimers = new Map<number, ReturnType<typeof setTimeout>>();

export function setView(view: ViewId): void {
  uiStore.set((state) => ({ ...state, view }));
}

export function setMini(mini: boolean): void {
  uiStore.set((state) => ({ ...state, mini }));
}

export function setFullscreen(fullscreen: boolean): void {
  uiStore.set((state) => ({ ...state, fullscreen }));
}

export function openPluginSettings(pluginId: string): void {
  uiStore.set((state) => ({ ...state, pluginSettingsId: pluginId }));
}

export function closePluginSettings(): void {
  uiStore.set((state) => ({ ...state, pluginSettingsId: null }));
}

export function openShortcuts(): void {
  uiStore.set((state) => ({ ...state, shortcutsOpen: true }));
}

export function closeShortcuts(): void {
  uiStore.set((state) => ({ ...state, shortcutsOpen: false }));
}

export function markReady(): void {
  uiStore.set((state) => ({ ...state, ready: true, error: null }));
}

export function setFatalError(error: string): void {
  uiStore.set((state) => ({ ...state, error, ready: false }));
}

export function pushToast(message: string, tone: ToastTone = 'info'): void {
  const id = ++toastId;
  uiStore.set((state) => ({ ...state, toasts: [...state.toasts, { id, message, tone }] }));
  const timer = setTimeout(
    () => {
      dismissToast(id);
    },
    tone === 'error' ? 5000 : 3200,
  );
  toastTimers.set(id, timer);
}

export function dismissToast(id: number): void {
  const timer = toastTimers.get(id);
  if (timer) {
    clearTimeout(timer);
    toastTimers.delete(id);
  }
  uiStore.set((state) => ({ ...state, toasts: state.toasts.filter((toast) => toast.id !== id) }));
}
