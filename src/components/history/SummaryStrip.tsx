/** Four quiet summary cells above the history chart. */
import { useI18n } from '@/i18n';
import { formatMinutes } from '@/lib/format';
import type { HistoryStats } from '@/lib/stats';

export interface SummaryStripProps {
  stats: HistoryStats;
}

export function SummaryStrip({ stats }: SummaryStripProps): React.JSX.Element {
  const { t } = useI18n();
  const hours = (stats.focusMs / 3_600_000).toFixed(1);
  const average = formatMinutes(stats.avgFocusMs / 60_000);

  return (
    <div className="summary">
      <div className="cell">
        <b>{hours}</b>
        <span>{t('history.hours')}</span>
      </div>
      <div className="cell">
        <b>{stats.completedFocus}</b>
        <span>{t('history.done')}</span>
      </div>
      <div className="cell">
        <b>
          {stats.streak}
          <small>{t('history.streakUnit')}</small>
        </b>
        <span>{t('history.streak')}</span>
      </div>
      <div className="cell">
        <b>
          {average}
          <small>{t('history.minuteUnit')}</small>
        </b>
        <span>{t('history.avg')}</span>
      </div>
    </div>
  );
}
