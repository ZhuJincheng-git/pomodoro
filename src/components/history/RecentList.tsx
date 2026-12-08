/** Newest-first list of completed sessions with a relative time label. */
import { useMemo } from 'react';

import { Icon } from '@/components/ui/Icon';
import { useI18n, type TFunction } from '@/i18n';
import { cn } from '@/lib/cn';
import {
  durationMinutes,
  formatTimeOfDay,
  relativeMoment,
  type RelativeMoment,
} from '@/lib/format';
import { recentSessions } from '@/lib/stats';
import type { SessionRecord } from '@/types/contract';

export interface RecentListProps {
  sessions: SessionRecord[];
  locale: string;
  now?: Date;
}

function relativeLabel(t: TFunction, moment: RelativeMoment): string {
  switch (moment.unit) {
    case 'now':
      return t('time.justNow');
    case 'minute':
      return t('time.minutesAgo', { count: moment.value });
    case 'hour':
      return t('time.hoursAgo', { count: moment.value });
    case 'day':
      return moment.value <= 1 ? t('time.yesterday') : t('time.daysAgo', { count: moment.value });
  }
}

export function RecentList({
  sessions,
  locale,
  now = new Date(),
}: RecentListProps): React.JSX.Element {
  const { t } = useI18n();
  const recent = useMemo(() => recentSessions(sessions, 8), [sessions]);

  if (recent.length === 0) {
    return (
      <div className="empty">
        <Icon name="history" />
        <span>{t('history.empty')}</span>
      </div>
    );
  }

  return (
    <div className="sessions">
      {recent.map((session) => {
        const focus = session.kind === 'focus';
        return (
          <div className="s-item" key={session.id}>
            <span className={cn('s-dot', !focus && 'brk')} />
            <span className="t">
              {durationMinutes(session.durationSec)} {t('history.minuteUnit')}
            </span>
            <span className="w">
              {formatTimeOfDay(session.endedAt, locale)} ·{' '}
              {relativeLabel(t, relativeMoment(session.endedAt, now))}
            </span>
          </div>
        );
      })}
    </div>
  );
}
