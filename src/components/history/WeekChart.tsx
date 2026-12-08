/**
 * Seven day focus/break chart. No axes or gridlines: the quiet look of the
 * reference design, where bar height alone carries the data.
 */
import { useI18n } from '@/i18n';
import { dayKey, formatMinutes, formatWeekday } from '@/lib/format';
import type { DayBucket } from '@/lib/stats';

export interface WeekChartProps {
  week: DayBucket[];
  locale: string;
}

/** Bar height as a fraction of the week maximum; empty days keep a 2px stub. */
function barHeight(minutes: number, max: number): string {
  const ratio = Math.min(1, minutes / max);
  return `max(2px, calc(var(--chart-h) * ${ratio.toFixed(3)}))`;
}

export function WeekChart({ week, locale }: WeekChartProps): React.JSX.Element {
  const { t } = useI18n();
  const max = Math.max(1, ...week.map((day) => Math.max(day.focusMin, day.breakMin)));
  const unit = t('history.minuteUnit');

  const description = week
    .map((day) => {
      const weekday = formatWeekday(day.date, locale, 'short');
      return `${weekday} ${t('history.focus')} ${formatMinutes(day.focusMin)} ${unit}, ${t(
        'history.break',
      )} ${formatMinutes(day.breakMin)} ${unit}`;
    })
    .join(' · ');

  return (
    <div className="chart" role="img" aria-label={`${t('history.week')}: ${description}`}>
      {week.map((day) => {
        const focusTitle = `${t('history.focus')} ${formatMinutes(day.focusMin)} ${unit}`;
        const breakTitle = `${t('history.break')} ${formatMinutes(day.breakMin)} ${unit}`;

        return (
          <div className="day-col" key={dayKey(day.date)}>
            <div className="day">
              <span
                className="bar"
                style={{ height: barHeight(day.focusMin, max) }}
                title={focusTitle}
              />
              <span
                className="bar brk"
                style={{ height: barHeight(day.breakMin, max) }}
                title={breakTitle}
              />
            </div>
            <span className="day-label">{formatWeekday(day.date, locale, 'short')}</span>
          </div>
        );
      })}
    </div>
  );
}
