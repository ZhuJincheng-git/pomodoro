/** Timer state mirrored from the Rust engine, plus the high-frequency tick. */
import { ipc } from '@/api/ipc';
import { createStore } from '@/store/createStore';
import type { TickPayload, TimerSnapshot } from '@/types/contract';

export interface TimerState {
  snapshot: TimerSnapshot | null;
  remainingMs: number;
  progress: number;
  autoAdvancing: boolean;
}

const initialState: TimerState = {
  snapshot: null,
  remainingMs: 0,
  progress: 0,
  autoAdvancing: false,
};

export const timerStore = createStore<TimerState>(initialState);

export function applySnapshot(snapshot: TimerSnapshot): void {
  timerStore.set({
    snapshot,
    remainingMs: snapshot.remainingMs,
    progress: snapshot.progress,
    autoAdvancing: false,
  });
}

export function applyTick(tick: TickPayload): void {
  timerStore.set((state) => {
    if (
      state.remainingMs === tick.remainingMs &&
      state.progress === tick.progress &&
      state.autoAdvancing === tick.autoAdvancing
    ) {
      return state;
    }
    return {
      ...state,
      remainingMs: tick.remainingMs,
      progress: tick.progress,
      autoAdvancing: tick.autoAdvancing,
    };
  });
}

export function resetTimerState(): void {
  timerStore.set(initialState);
}

// ---------------------------------------------------------------------------
// Actions — every action returns the fresh snapshot so callers can await it.
// ---------------------------------------------------------------------------

export const timerActions = {
  start: () => ipc.startTimer().then(applySnapshot),
  pause: () => ipc.pauseTimer().then(applySnapshot),
  toggle: () => ipc.toggleTimer().then(applySnapshot),
  reset: () => ipc.resetTimer().then(applySnapshot),
  next: () => ipc.nextSegment().then(applySnapshot),
  prev: () => ipc.prevSegment().then(applySnapshot),
  select: (index: number) => ipc.selectSegment(index).then(applySnapshot),
  refresh: () => ipc.timerSnapshot().then(applySnapshot),
};

// ---------------------------------------------------------------------------
// Selectors
// ---------------------------------------------------------------------------

export const selectRemainingSeconds = (state: TimerState): number =>
  Math.max(0, Math.ceil(state.remainingMs / 1000));

export const selectRunning = (state: TimerState): boolean => state.snapshot?.status === 'running';
