import { AnimatedTime } from '@/components/ui/AnimatedTime';
import { Icon } from '@/components/ui/Icon';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { runAction } from '@/lib/actions';
import { cn } from '@/lib/cn';
import { formatClock } from '@/lib/format';
import { segmentLabelKey } from '@/lib/segments';
import { exitMini } from '@/lib/windowController';
import { timerActions, timerStore } from '@/store/timer';
import { uiStore } from '@/store/ui';

/** The always-on-top mini player shown when the window is morphed small. */
export function MiniView(): React.JSX.Element {
  const { t } = useI18n();
  const mini = useStore(uiStore, (state) => state.mini);
  const snapshot = useStore(timerStore, (state) => state.snapshot);
  const remainingMs = useStore(timerStore, (state) => state.remainingMs);
  const progress = useStore(timerStore, (state) => state.progress);

  const status = snapshot?.status ?? 'idle';
  const running = status === 'running';
  const isComplete = status === 'segmentComplete' || status === 'sessionComplete';
  const active = snapshot?.schedule[snapshot.index];
  const isBreak = !isComplete && active?.kind !== 'focus';
  const next = snapshot?.schedule[snapshot.index + 1];

  const display = isComplete ? t('timer.complete') : formatClock(remainingMs);
  const subLabel = isComplete
    ? next
      ? t('timer.next')
      : t('timer.sessionComplete')
    : active
      ? t(segmentLabelKey(active.kind))
      : '';
  const shownProgress = isComplete ? 1 : Math.min(1, Math.max(0, progress));

  return (
    <div
      className={cn('mini-inside', isBreak && 'is-break', isComplete && 'is-done')}
      aria-hidden={!mini}
      data-tauri-drag-region="deep"
    >
      <button
        type="button"
        className="mini-exp"
        aria-label={t('window.normal')}
        title={t('window.normal')}
        tabIndex={mini ? 0 : -1}
        onClick={() => {
          void exitMini();
        }}
      >
        <Icon name="expand" />
      </button>

      <div className="mini-info">
        <AnimatedTime
          className={cn('mini-time', isComplete && 'is-done')}
          text={display}
          animate={running && !isComplete}
        />
        <div className="mini-bar">
          <i style={{ width: `${shownProgress * 100}%` }} />
        </div>
        <div className="mini-sub">{subLabel}</div>
      </div>

      <button
        type="button"
        className="mini-ctrl"
        aria-label={running ? t('timer.pause') : t('timer.start')}
        title={running ? t('timer.pause') : t('timer.start')}
        tabIndex={mini ? 0 : -1}
        onClick={() => {
          runAction(() => timerActions.toggle());
        }}
      >
        <Icon name={running ? 'pause' : 'play'} />
      </button>
    </div>
  );
}
