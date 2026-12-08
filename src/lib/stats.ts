/** Pure statistics derived from the stored session history. */
import { addDays, dayKey, startOfDay } from '@/lib/format';
import type { SessionRecord } from '@/types/contract';

export interface DayBucket {
  date: Date;
  focusMin: number;
  breakMin: number;
  focusCount: number;
}

export interface HistoryStats {
  focusMs: number;
  breakMs: number;
  completedFocus: number;
  completedBreaks: number;
  avgFocusMs: number;
  /** Consecutive days (ending today or yesterday) with at least one focus. */
  streak: number;
  /** Last seven local days, oldest first. */
  week: DayBucket[];
}

const EMPTY_WEEK = (now: Date): DayBucket[] => {
  const today = startOfDay(now);
  return Array.from({ length: 7 }, (_, index) => ({
    date: addDays(today, index - 6),
    focusMin: 0,
    breakMin: 0,
    focusCount: 0,
  }));
};

export function computeStats(sessions: SessionRecord[], now: Date = new Date()): HistoryStats {
  let focusMs = 0;
  let breakMs = 0;
  let completedFocus = 0;
  let completedBreaks = 0;
  const focusDays = new Set<string>();

  for (const session of sessions) {
    const milliseconds = session.durationSec * 1000;
    if (session.kind === 'focus') {
      focusMs += milliseconds;
      completedFocus += 1;
      focusDays.add(dayKey(new Date(session.endedAt)));
    } else {
      breakMs += milliseconds;
      completedBreaks += 1;
    }
  }

  const week = EMPTY_WEEK(now);
  const buckets = new Map(week.map((bucket) => [dayKey(bucket.date), bucket]));
  for (const session of sessions) {
    const bucket = buckets.get(dayKey(new Date(session.endedAt)));
    if (!bucket) {
      continue;
    }
    if (session.kind === 'focus') {
      bucket.focusMin += session.durationSec / 60;
      bucket.focusCount += 1;
    } else {
      bucket.breakMin += session.durationSec / 60;
    }
  }

  let streak = 0;
  let cursor = startOfDay(now);
  if (!focusDays.has(dayKey(cursor))) {
    cursor = addDays(cursor, -1);
  }
  while (focusDays.has(dayKey(cursor))) {
    streak += 1;
    cursor = addDays(cursor, -1);
  }

  return {
    focusMs,
    breakMs,
    completedFocus,
    completedBreaks,
    avgFocusMs: completedFocus > 0 ? focusMs / completedFocus : 0,
    streak,
    week,
  };
}

/** Newest-first slice of the history for the "recent" list. */
export function recentSessions(sessions: SessionRecord[], limit = 8): SessionRecord[] {
  return sessions.slice(0, limit);
}
