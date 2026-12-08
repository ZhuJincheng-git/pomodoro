/**
 * Delivery of completion reminders.
 *
 * `system` is handled natively in Rust (the frontend does nothing). The other
 * two modes are intentionally shell-level:
 *
 * - `toast`: show the normal in-app toast; reveal the window when it was hidden
 *   or minimised (a toast inside the tray would never be seen);
 * - `enhanced`: switch to the timer page, reveal the window and enter fullscreen
 *   so the completed session is impossible to miss.
 */
import { windowApi } from '@/api/window';
import { translate } from '@/i18n';
import { enterFullscreen, exitMini } from '@/lib/windowController';
import { logFailure } from '@/lib/log';
import { pushToast, setView, uiStore } from '@/store/ui';
import type {
  LanguageId,
  ReminderMode,
  SegmentCompletedPayload,
  TimerSnapshot,
} from '@/types/contract';

export interface ReminderText {
  title: string;
  body: string;
}

/** Build the title/body pair used by the in-app toast and as a fallback. */
export function reminderText(
  language: LanguageId,
  completed: SegmentCompletedPayload,
): ReminderText {
  const { completedKind, nextKind, sessionComplete, snapshot } = completed;
  const t = (key: Parameters<typeof translate>[1], vars?: Record<string, string | number>) =>
    translate(language, key, vars);

  if (sessionComplete) {
    return {
      title: t('reminder.sessionTitle'),
      body: t('reminder.sessionBody', {
        segments: snapshot.schedule.length,
        minutes: Math.round(snapshot.focusedMs / 60_000),
      }),
    };
  }

  const next = snapshot.schedule[snapshot.index + 1];
  const nextMinutes = next ? Math.ceil(next.durationSec / 60) : 0;

  if (completedKind === 'focus') {
    return {
      title: t('reminder.focusTitle'),
      body: t('reminder.focusBody', {
        minutes: nextMinutes,
        break: t(nextKind === 'longBreak' ? 'reminder.longBreak' : 'reminder.shortBreak'),
      }),
    };
  }

  return {
    title: t('reminder.breakTitle'),
    body: t('reminder.breakBody', { minutes: nextMinutes }),
  };
}

async function revealWindow(): Promise<void> {
  const [visible, minimized] = await Promise.all([windowApi.isVisible(), windowApi.isMinimized()]);
  if (!visible || minimized) {
    await windowApi.show();
  }
}

/** Deliver one completion reminder; errors never bubble into the timer. */
export async function deliverReminder(
  completed: SegmentCompletedPayload,
  mode: ReminderMode,
  language: LanguageId,
): Promise<void> {
  if (mode === 'system') {
    return;
  }

  const text = reminderText(language, completed);

  if (mode === 'toast') {
    try {
      await revealWindow();
      if (uiStore.get().mini) {
        await exitMini();
      }
    } catch (error) {
      logFailure('[reminder] could not reveal the window', error);
    }
    pushToast(`${text.title} · ${text.body}`, 'success');
    return;
  }

  // Enhanced: fullscreen timer page.
  setView('timer');
  try {
    await windowApi.show();
    if (uiStore.get().mini) {
      await exitMini();
    }
    await enterFullscreen();
  } catch (error) {
    logFailure('[reminder] could not open the fullscreen timer', error);
    // Never lose the reminder entirely if a native window call fails.
    pushToast(`${text.title} · ${text.body}`, 'success');
  }
}

/** Test-friendly helper mirroring the Rust `next_segment_minutes` logic. */
export function nextSegmentMinutes(snapshot: TimerSnapshot): number {
  const next = snapshot.schedule[snapshot.index + 1];
  return next ? Math.ceil(next.durationSec / 60) : 0;
}
