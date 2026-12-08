/** Typed event subscriptions for the events emitted by the Rust core. */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import {
  EVENTS,
  type AppSettings,
  type PluginEventPayload,
  type SegmentCompletedPayload,
  type TickPayload,
  type TimerSnapshot,
  type UiCommandPayload,
} from '@/types/contract';

function subscribe<T>(name: string, handler: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(name, (event) => {
    handler(event.payload);
  });
}

export const events = {
  onTimerSnapshot: (handler: (payload: TimerSnapshot) => void) =>
    subscribe<TimerSnapshot>(EVENTS.timerSnapshot, handler),
  onTimerTick: (handler: (payload: TickPayload) => void) =>
    subscribe<TickPayload>(EVENTS.timerTick, handler),
  onSegmentCompleted: (handler: (payload: SegmentCompletedPayload) => void) =>
    subscribe<SegmentCompletedPayload>(EVENTS.segmentCompleted, handler),
  onSettingsChanged: (handler: (payload: AppSettings) => void) =>
    subscribe<AppSettings>(EVENTS.settingsChanged, handler),
  onUiCommand: (handler: (payload: UiCommandPayload) => void) =>
    subscribe<UiCommandPayload>(EVENTS.uiCommand, handler),
  /** Executable-plugin hooks emitted by the Rust runtime. */
  onPluginEvent: (handler: (payload: PluginEventPayload) => void) =>
    subscribe<PluginEventPayload>(EVENTS.pluginEvent, handler),
};

/** Remove every subscription returned by the helpers above. */
export async function disposeAll(unlisteners: UnlistenFn[]): Promise<void> {
  await Promise.all(unlisteners.map((unlisten) => Promise.resolve(unlisten())));
}
