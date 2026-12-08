import { describe, expect, it } from 'vitest';

import { computeStats, recentSessions } from '@/lib/stats';
import type { SessionRecord } from '@/types/contract';

function record(
  kind: SessionRecord['kind'],
  endedAt: Date,
  durationMin: number,
  id = `${kind}-${endedAt.getTime()}`,
): SessionRecord {
  const ended = endedAt.toISOString();
  const started = new Date(endedAt.getTime() - durationMin * 60_000).toISOString();
  return {
    id,
    kind,
    startedAt: started,
    endedAt: ended,
    durationSec: durationMin * 60,
    planTotalMin: 60,
    rhythmId: 'std',
  };
}

describe('computeStats', () => {
  const now = new Date(2026, 11, 8, 12, 0, 0);

  it('returns an empty summary without sessions', () => {
    const stats = computeStats([], now);
    expect(stats.focusMs).toBe(0);
    expect(stats.completedFocus).toBe(0);
    expect(stats.streak).toBe(0);
    expect(stats.avgFocusMs).toBe(0);
    expect(stats.week).toHaveLength(7);
    expect(stats.week.every((day) => day.focusMin === 0)).toBe(true);
  });

  it('accumulates focus and break totals', () => {
    const session: SessionRecord[] = [
      record('focus', new Date(2026, 11, 8, 11), 25),
      record('shortBreak', new Date(2026, 11, 8, 11, 30), 5),
      record('focus', new Date(2026, 11, 8, 10), 25),
    ];
    const stats = computeStats(session, now);
    expect(stats.completedFocus).toBe(2);
    expect(stats.completedBreaks).toBe(1);
    expect(stats.focusMs).toBe(50 * 60_000);
    expect(stats.breakMs).toBe(5 * 60_000);
    expect(stats.avgFocusMs).toBe(25 * 60_000);
  });

  it('counts a streak ending today', () => {
    const sessions = [
      record('focus', new Date(2026, 11, 8, 9), 25),
      record('focus', new Date(2026, 11, 7, 9), 25, 'yesterday'),
      record('focus', new Date(2026, 11, 6, 9), 25, 'two-days-ago'),
    ];
    expect(computeStats(sessions, now).streak).toBe(3);
  });

  it('counts a streak ending yesterday when today has no focus yet', () => {
    const sessions = [
      record('focus', new Date(2026, 11, 7, 9), 25),
      record('focus', new Date(2026, 11, 6, 9), 25, 'two-days-ago'),
    ];
    expect(computeStats(sessions, now).streak).toBe(2);
  });

  it('breaks the streak on a missing day', () => {
    const sessions = [
      record('focus', new Date(2026, 11, 8, 9), 25),
      record('focus', new Date(2026, 11, 6, 9), 25, 'two-days-ago'),
    ];
    expect(computeStats(sessions, now).streak).toBe(1);
  });

  it('buckets the last seven local days, ignoring older sessions', () => {
    const sessions = [
      record('focus', new Date(2026, 11, 8, 9), 25),
      record('focus', new Date(2026, 11, 8, 10), 25, 'today-2'),
      record('shortBreak', new Date(2026, 11, 8, 11), 5),
      record('focus', new Date(2026, 11, 1, 9), 25, 'too-old'),
    ];
    const stats = computeStats(sessions, now);
    const today = stats.week[6];
    expect(today?.focusMin).toBe(50);
    expect(today?.breakMin).toBe(5);
    expect(today?.focusCount).toBe(2);
    expect(stats.week.every((day, index) => index === 6 || day.focusMin === 0)).toBe(true);
  });
});

describe('recentSessions', () => {
  it('returns the newest slice as provided by the history store', () => {
    const sessions = [
      record('focus', new Date(2026, 11, 8, 9), 25, 'a'),
      record('focus', new Date(2026, 11, 7, 9), 25, 'b'),
      record('focus', new Date(2026, 11, 6, 9), 25, 'c'),
    ];
    expect(recentSessions(sessions, 2).map((session) => session.id)).toEqual(['a', 'b']);
  });
});
