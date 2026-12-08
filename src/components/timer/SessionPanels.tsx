import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { runAction } from '@/lib/actions';
import { cn } from '@/lib/cn';
import { durationMinutes } from '@/lib/format';
import { segmentLabelKey } from '@/lib/segments';
import { timerActions, timerStore } from '@/store/timer';

/** Left hand summary of the current session. */
export function SessionSummary(): React.JSX.Element | null {
  const { t } = useI18n();
  const snapshot = useStore(timerStore, (state) => state.snapshot);
  const progress = useStore(timerStore, (state) => state.progress);

  if (!snapshot) {
    return null;
  }

  const unit = t('settings.minuteUnit');
  const segUnit = t('timer.segUnit');
  const active = snapshot.schedule[snapshot.index];
  const activeFocusMs =
    active?.kind === 'focus' && (snapshot.status === 'running' || snapshot.status === 'paused')
      ? active.durationSec * 1000 * progress
      : 0;
  const focusedMin = Math.round((snapshot.focusedMs + activeFocusMs) / 60_000);

  return (
    <aside className="side left" aria-label={t('timer.session')}>
      <div className="side-h">{t('timer.session')}</div>
      <div className="side-row">
        <span>{t('timer.total')}</span>
        <b>
          {snapshot.planTotalMin} {unit}
        </b>
      </div>
      <div className="side-row">
        <span>{t('timer.segments')}</span>
        <b>
          {snapshot.schedule.length} {segUnit}
        </b>
      </div>
      <div className="side-row">
        <span>{t('timer.focused')}</span>
        <b>
          {focusedMin} {unit}
        </b>
      </div>
    </aside>
  );
}

/** Right hand schedule list; clicking an entry jumps to that segment. */
export function SegmentList(): React.JSX.Element | null {
  const { t } = useI18n();
  const snapshot = useStore(timerStore, (state) => state.snapshot);

  if (!snapshot) {
    return null;
  }

  const unit = t('settings.minuteUnit');
  const sessionComplete = snapshot.status === 'sessionComplete';

  return (
    <aside className="side right" aria-label={t('timer.schedule')}>
      <div className="side-h">{t('timer.schedule')}</div>
      <div className="seglist">
        {snapshot.schedule.map((segment) => {
          // During `segmentComplete` no entry is active, which keeps the last
          // completed segment from looking selected while it waits for a tick.
          const isActive = segment.state === 'active' && !sessionComplete;
          const isPast = segment.state === 'done';
          return (
            <button
              key={segment.index}
              type="button"
              className={cn('seg', isActive && 'on', isPast && 'past')}
              title={t('timer.jump')}
              onClick={() => {
                runAction(() => timerActions.select(segment.index));
              }}
            >
              <i className={segment.kind === 'focus' ? 'f' : 'b'} />
              <span>{t(segmentLabelKey(segment.kind))}</span>
              <b>
                {durationMinutes(segment.durationSec)} {unit}
              </b>
            </button>
          );
        })}
      </div>
    </aside>
  );
}
