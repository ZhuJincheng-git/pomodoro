import { describe, expect, it } from 'vitest';

import {
  clamp,
  dayKey,
  formatClock,
  formatMinutes,
  minutesBetween,
  relativeMoment,
  startOfDay,
} from '@/lib/format';

describe('formatClock', () => {
  it('formats whole minutes with two digit fields', () => {
    expect(formatClock(25 * 60_000)).toBe('25:00');
    expect(formatClock(0)).toBe('00:00');
    expect(formatClock(59_000)).toBe('00:59');
  });

  it('rounds partial seconds up so the clock never shows a finished segment early', () => {
    expect(formatClock(59_001)).toBe('01:00');
    expect(formatClock(1)).toBe('00:01');
  });

  it('grows past 100 minutes without truncating', () => {
    expect(formatClock(120 * 60_000)).toBe('120:00');
  });

  it('never renders negative time', () => {
    expect(formatClock(-500)).toBe('00:00');
  });
});

describe('formatMinutes', () => {
  it('drops the fraction for whole numbers', () => {
    expect(formatMinutes(25)).toBe('25');
  });

  it('keeps one decimal for fractions', () => {
    expect(formatMinutes(4.5)).toBe('4.5');
  });
});

describe('clamp', () => {
  it('clamps into the inclusive range', () => {
    expect(clamp(-1, 0, 10)).toBe(0);
    expect(clamp(11, 0, 10)).toBe(10);
    expect(clamp(4, 0, 10)).toBe(4);
  });
});

describe('dayKey', () => {
  it('uses the local calendar day', () => {
    expect(dayKey(new Date(2026, 11, 8, 23, 59))).toBe('2026-12-08');
    expect(dayKey(new Date(2026, 0, 1, 0, 0))).toBe('2026-01-01');
  });
});

describe('startOfDay', () => {
  it('removes the time component without mutating the input', () => {
    const input = new Date(2026, 5, 3, 18, 42, 11);
    const start = startOfDay(input);
    expect(start.getHours()).toBe(0);
    expect(start.getMinutes()).toBe(0);
    expect(input.getHours()).toBe(18);
  });
});

describe('minutesBetween', () => {
  it('returns rounded minutes', () => {
    expect(minutesBetween('2026-01-01T10:00:00.000Z', '2026-01-01T10:25:00.000Z')).toBe(25);
  });
});

describe('relativeMoment', () => {
  const now = new Date(2026, 11, 8, 12, 0, 0);

  it('uses "now" under a minute', () => {
    expect(relativeMoment(new Date(now.getTime() - 30_000).toISOString(), now)).toEqual({
      unit: 'now',
      value: 0,
    });
  });

  it('reports minutes, hours and days', () => {
    expect(relativeMoment(new Date(now.getTime() - 25 * 60_000).toISOString(), now)).toEqual({
      unit: 'minute',
      value: 25,
    });
    expect(relativeMoment(new Date(now.getTime() - 3 * 3_600_000).toISOString(), now)).toEqual({
      unit: 'hour',
      value: 3,
    });
    expect(relativeMoment(new Date(now.getTime() - 2 * 86_400_000).toISOString(), now)).toEqual({
      unit: 'day',
      value: 2,
    });
  });
});
