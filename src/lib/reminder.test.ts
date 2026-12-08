import { describe, expect, it } from 'vitest';

import { nextSegmentMinutes, reminderText } from '@/lib/reminder';
import type { SegmentCompletedPayload, TimerSnapshot } from '@/types/contract';

function snapshot(overrides: Partial<TimerSnapshot> = {}): TimerSnapshot {
  return {
    status: 'segmentComplete',
    schedule: [
      { index: 0, kind: 'focus', durationSec: 1500, state: 'done' },
      { index: 1, kind: 'shortBreak', durationSec: 300, state: 'active' },
      { index: 2, kind: 'focus', durationSec: 1500, state: 'pending' },
    ],
    index: 0,
    remainingMs: 0,
    durationMs: 1_500_000,
    progress: 1,
    focusedMs: 1_500_000,
    planTotalMin: 60,
    effectiveRhythm: { focusMin: 25, shortMin: 5, longMin: 15, every: 4 },
    ...overrides,
  };
}

function completed(overrides: Partial<SegmentCompletedPayload> = {}): SegmentCompletedPayload {
  return {
    completedKind: 'focus',
    nextKind: 'shortBreak',
    sessionComplete: false,
    snapshot: snapshot(),
    ...overrides,
  };
}

describe('reminderText', () => {
  it('describes a completed focus segment and the next break in Chinese', () => {
    const text = reminderText('zh', completed());
    expect(text.title).toBe('专注完成');
    expect(text.body).toContain('5 分钟');
    expect(text.body).toContain('短休息');
  });

  it('describes a completed break and the next focus segment in English', () => {
    const text = reminderText(
      'en',
      completed({
        completedKind: 'shortBreak',
        nextKind: 'focus',
        snapshot: snapshot({
          schedule: [
            { index: 0, kind: 'shortBreak', durationSec: 300, state: 'done' },
            { index: 1, kind: 'focus', durationSec: 1500, state: 'active' },
          ],
          index: 0,
          focusedMs: 1_500_000,
        }),
      }),
    );
    expect(text.title).toBe('Break over');
    expect(text.body).toContain('25 min');
  });

  it('uses the session summary when the whole plan is complete', () => {
    const text = reminderText(
      'zh',
      completed({
        sessionComplete: true,
        nextKind: null,
        snapshot: snapshot({ status: 'sessionComplete', focusedMs: 2_400_000, index: 2 }),
      }),
    );
    expect(text.title).toContain('本次专注完成');
    expect(text.body).toContain('3 个时段');
    expect(text.body).toContain('40 分钟');
  });

  it('uses the long-break wording when the break type is long', () => {
    const text = reminderText(
      'zh',
      completed({
        nextKind: 'longBreak',
        snapshot: snapshot({
          schedule: [
            { index: 0, kind: 'focus', durationSec: 1500, state: 'done' },
            { index: 1, kind: 'longBreak', durationSec: 900, state: 'active' },
          ],
        }),
      }),
    );
    expect(text.body).toContain('15 分钟');
    expect(text.body).toContain('长休息');
  });
});

describe('nextSegmentMinutes', () => {
  it('rounds the next segment up to whole minutes', () => {
    expect(nextSegmentMinutes(snapshot())).toBe(5);
    expect(
      nextSegmentMinutes(
        snapshot({
          index: 1,
          schedule: [
            { index: 0, kind: 'focus', durationSec: 1500, state: 'done' },
            { index: 1, kind: 'shortBreak', durationSec: 300, state: 'done' },
            { index: 2, kind: 'focus', durationSec: 901, state: 'active' },
          ],
        }),
      ),
    ).toBe(16);
  });

  it('returns zero when there is no next segment', () => {
    expect(nextSegmentMinutes(snapshot({ index: 2 }))).toBe(0);
  });
});
