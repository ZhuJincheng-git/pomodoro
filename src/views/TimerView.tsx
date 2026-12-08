import { useRef } from 'react';

import { TOMATO_PLUGIN_ID } from '@/lib/constants';
import { useDialSize } from '@/hooks/useDialSize';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { Dial } from '@/components/timer/Dial';
import { SessionSummary, SegmentList } from '@/components/timer/SessionPanels';
import { TimerDock } from '@/components/timer/TimerDock';
import { settingsStore } from '@/store/settings';
import { timerStore } from '@/store/timer';

/** Main pomodoro view. */
export function TimerView({ active }: { active: boolean }): React.JSX.Element {
  const { t } = useI18n();
  const snapshot = useStore(timerStore, (state) => state.snapshot);
  const tomatoFace = useStore(
    settingsStore,
    (state) => state.settings?.plugins[TOMATO_PLUGIN_ID] === true,
  );
  const wrapRef = useRef<HTMLDivElement>(null);
  useDialSize(wrapRef);

  const isComplete =
    snapshot?.status === 'segmentComplete' || snapshot?.status === 'sessionComplete';
  const phase = snapshot
    ? isComplete
      ? t('timer.complete')
      : `${snapshot.index + 1} / ${snapshot.schedule.length}`
    : '';

  return (
    <div className="tgrid">
      <SessionSummary />
      <div className="tmain">
        <div className="phase" aria-hidden={isComplete}>
          {phase}
        </div>
        <div className="ringwrap" ref={wrapRef}>
          <Dial tomato={tomatoFace} active={active} />
        </div>
        <TimerDock />
      </div>
      <SegmentList />
    </div>
  );
}
