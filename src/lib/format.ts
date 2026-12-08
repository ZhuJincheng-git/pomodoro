/** Framework-free formatting helpers. */

/** `mm:ss` (or `h:mm:ss` style length growth for 100+ minute segments). */
export function formatClock(totalMs: number): string {
  const seconds = Math.max(0, Math.ceil(totalMs / 1000));
  const minutes = Math.floor(seconds / 60);
  const rest = seconds % 60;
  return `${String(minutes).padStart(2, '0')}:${String(rest).padStart(2, '0')}`;
}

/** "25" for 25 minutes, "4:30" for 4.5 minutes. */
export function formatMinutes(minutes: number): string {
  const rounded = Math.round(minutes * 10) / 10;
  return Number.isInteger(rounded) ? String(rounded) : rounded.toFixed(1);
}

/** Duration in whole minutes, rounded up; used for labels like "25 分". */
export function durationMinutes(seconds: number): number {
  return Math.max(1, Math.round(seconds / 60));
}

/** Local calendar day key, e.g. `2026-12-08`. */
export function dayKey(date: Date): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

export function startOfDay(date: Date): Date {
  const copy = new Date(date);
  copy.setHours(0, 0, 0, 0);
  return copy;
}

export function addDays(date: Date, days: number): Date {
  const copy = new Date(date);
  copy.setDate(copy.getDate() + days);
  return copy;
}

export function isSameDay(a: Date, b: Date): boolean {
  return dayKey(a) === dayKey(b);
}

/** Difference in minutes between two ISO timestamps, rounded. */
export function minutesBetween(startIso: string, endIso: string): number {
  const start = new Date(startIso).getTime();
  const end = new Date(endIso).getTime();
  return Math.max(0, Math.round((end - start) / 60_000));
}

export type RelativeUnit = 'now' | 'minute' | 'hour' | 'day';

export interface RelativeMoment {
  unit: RelativeUnit;
  value: number;
}

/** Coarse relative time, translated by the caller. */
export function relativeMoment(iso: string, now: Date = new Date()): RelativeMoment {
  const then = new Date(iso).getTime();
  const diffMs = Math.max(0, now.getTime() - then);
  const minutes = Math.floor(diffMs / 60_000);

  if (minutes < 1) {
    return { unit: 'now', value: 0 };
  }
  if (minutes < 60) {
    return { unit: 'minute', value: minutes };
  }
  const hours = Math.floor(minutes / 60);
  if (hours < 24) {
    return { unit: 'hour', value: hours };
  }
  const days = Math.floor(hours / 24);
  return { unit: 'day', value: days };
}

const weekdayFormatters = new Map<string, Intl.DateTimeFormat>();

export function formatWeekday(
  date: Date,
  locale: string,
  style: 'short' | 'narrow' = 'short',
): string {
  const key = `${locale}:${style}`;
  let formatter = weekdayFormatters.get(key);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(locale, { weekday: style });
    weekdayFormatters.set(key, formatter);
  }
  return formatter.format(date);
}

const timeFormatters = new Map<string, Intl.DateTimeFormat>();

export function formatTimeOfDay(iso: string, locale: string): string {
  let formatter = timeFormatters.get(locale);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit' });
    timeFormatters.set(locale, formatter);
  }
  return formatter.format(new Date(iso));
}

/** Clamp a number into an inclusive range. */
export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}
