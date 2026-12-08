import { useEffect, useRef, useState } from 'react';

import { Icon } from '@/components/ui/Icon';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { runAction } from '@/lib/actions';
import { cn } from '@/lib/cn';
import { timerActions, timerStore } from '@/store/timer';
import type { TimerStatus } from '@/types/contract';

/** Primary play/pause button plus the reveal-on-activity reset button. */
export function TimerDock(): React.JSX.Element {
  const { t } = useI18n();
  const status = useStore(timerStore, (state) => state.snapshot?.status ?? 'idle');
  const hasNext = useStore(timerStore, (state) => {
    const snapshot = state.snapshot;
    return snapshot ? snapshot.index < snapshot.schedule.length - 1 : false;
  });
  const kind = useStore(
    timerStore,
    (state) => state.snapshot?.schedule[state.snapshot.index]?.kind ?? 'focus',
  );

  const [pulse, setPulse] = useState(false);
  const previousStatus = useRef<TimerStatus>(status);

  useEffect(() => {
    const before = previousStatus.current;
    previousStatus.current = status;
    if (status === 'running' && before !== 'running') {
      setPulse(true);
      const timer = window.setTimeout(() => {
        setPulse(false);
      }, 720);
      return () => {
        window.clearTimeout(timer);
      };
    }
    return undefined;
  }, [status]);

  const isComplete = status === 'segmentComplete' || status === 'sessionComplete';
  const running = status === 'running';
  const isBreak = !isComplete && kind !== 'focus';

  let title: string;
  if (running) {
    title = t('timer.pause');
  } else if (isComplete) {
    title = hasNext ? t('timer.next') : t('timer.restart');
  } else if (status === 'paused') {
    title = t('timer.resume');
  } else {
    title = t('timer.start');
  }

  const showReset = running || status === 'paused';

  return (
    <div className="dock">
      <button
        type="button"
        className={cn('ctrl', pulse && 'is-pulse', isBreak && 'is-break', isComplete && 'is-done')}
        aria-label={title}
        title={title}
        onClick={() => {
          runAction(() => timerActions.toggle());
        }}
      >
        <Icon name={running ? 'pause' : 'play'} />
      </button>
      <button
        type="button"
        className={cn('reset', showReset && 'is-shown')}
        aria-label={t('timer.reset')}
        title={t('timer.reset')}
        tabIndex={showReset ? 0 : -1}
        onClick={() => {
          runAction(() => timerActions.reset());
        }}
      >
        <Icon name="reset" />
      </button>
    </div>
  );
}
