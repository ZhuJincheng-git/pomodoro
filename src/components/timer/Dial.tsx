import { useEffect, useRef, useState } from 'react';

import { TomatoFace } from '@/components/timer/TomatoFace';
import { AnimatedTime } from '@/components/ui/AnimatedTime';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { cn } from '@/lib/cn';
import { formatClock } from '@/lib/format';
import { segmentLabelKey } from '@/lib/segments';
import { timerStore } from '@/store/timer';
import type { TimerStatus } from '@/types/contract';

const RADIUS = 124;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

/** The progress ring, comet and time readout. */
export function Dial({
  tomato = false,
  active = true,
}: {
  /** Replace the numeric readout with the built-in interactive tomato. */
  tomato?: boolean;
  /** Whether the timer view is currently visible. */
  active?: boolean;
}): React.JSX.Element {
  const { t } = useI18n();
  const snapshot = useStore(timerStore, (state) => state.snapshot);
  const remainingMs = useStore(timerStore, (state) => state.remainingMs);
  const progress = useStore(timerStore, (state) => state.progress);

  const [retracting, setRetracting] = useState(false);
  const previousStatus = useRef<TimerStatus | null>(null);

  useEffect(() => {
    const status = snapshot?.status ?? null;
    const before = previousStatus.current;
    previousStatus.current = status;
    if (status === 'idle' && (before === 'running' || before === 'paused')) {
      // Reset animates the arc back to full length instead of jumping.
      setRetracting(true);
      const timer = window.setTimeout(() => {
        setRetracting(false);
      }, 470);
      return () => {
        window.clearTimeout(timer);
      };
    }
    return undefined;
  }, [snapshot?.status]);

  if (!snapshot) {
    return <div className="ring" aria-hidden="true" />;
  }

  const activeSegment = snapshot.schedule[snapshot.index];
  const isComplete = snapshot.status === 'segmentComplete' || snapshot.status === 'sessionComplete';
  const isBreak = !isComplete && activeSegment?.kind !== 'focus';
  const shownProgress = isComplete ? 1 : Math.min(1, Math.max(0, progress));
  const next = snapshot.schedule[snapshot.index + 1];

  const display = isComplete ? t('timer.complete') : formatClock(remainingMs);
  const subLabel = isComplete
    ? next
      ? `${t(segmentLabelKey(next.kind))} ${formatClock(next.durationSec * 1000)}`
      : t('timer.sessionComplete')
    : activeSegment
      ? t(segmentLabelKey(activeSegment.kind))
      : '';

  return (
    <div
      className={cn(
        'ring',
        isBreak && 'is-break',
        isComplete && 'is-done',
        retracting && 'is-retracting',
        tomato && 'is-tomato',
      )}
    >
      <svg viewBox="0 0 286 286" aria-hidden="true">
        <g className="r-tick">
          <path d="M143 9 V2" />
          <path d="M277 143 H284" />
          <path d="M143 277 V284" />
          <path d="M9 143 H2" />
        </g>
        <circle className="r-track" cx="143" cy="143" r={RADIUS} />
        <circle
          className="r-prog"
          cx="143"
          cy="143"
          r={RADIUS}
          strokeDasharray={CIRCUMFERENCE}
          strokeDashoffset={CIRCUMFERENCE * (1 - shownProgress)}
          transform="rotate(-90 143 143)"
        />
        <g className="comet" style={{ transform: `rotate(${shownProgress * 360}deg)` }}>
          <circle className="c-halo" cx="143" cy="19" r="7" />
          <circle className="c-dot" cx="143" cy="19" r="3" />
          <circle className="c-ring" cx="143" cy="19" r="5" />
        </g>
      </svg>

      {tomato ? (
        <>
          <TomatoFace active={active} />
          {subLabel ? <div className="sub tomato-sub">{subLabel}</div> : null}
        </>
      ) : (
        <div className="readout">
          <div
            className="time-wrap"
            role="timer"
            aria-live="off"
            aria-label={
              isComplete ? display : t('timer.remaining', { time: formatClock(remainingMs) })
            }
          >
            <AnimatedTime
              className={cn('time', isComplete && 'is-done')}
              text={display}
              animate={snapshot.status === 'running' && !isComplete}
            />
          </div>
          <div className="sub">{subLabel}</div>
        </div>
      )}
    </div>
  );
}
