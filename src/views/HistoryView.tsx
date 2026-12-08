/** History view: totals, a quiet seven day chart and the latest sessions. */
import '@/styles/history.css';

import { useMemo } from 'react';

import { RecentList } from '@/components/history/RecentList';
import { SummaryStrip } from '@/components/history/SummaryStrip';
import { WeekChart } from '@/components/history/WeekChart';
import { GroupHeading } from '@/components/ui/SettingsRow';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { computeStats } from '@/lib/stats';
import { historyStore } from '@/store/history';

export function HistoryView(): React.JSX.Element {
  const sessions = useStore(historyStore, (state) => state.sessions);
  const { t, locale } = useI18n();
  const stats = useMemo(() => computeStats(sessions), [sessions]);

  return (
    <div className="sheet">
      <div className="hgrid">
        <div className="hgrid-main">
          <SummaryStrip stats={stats} />
          <WeekChart week={stats.week} locale={locale} />
        </div>
        <div className="hgrid-side">
          <GroupHeading>{t('history.recent')}</GroupHeading>
          <RecentList sessions={sessions} locale={locale} />
        </div>
      </div>
    </div>
  );
}

export default HistoryView;
