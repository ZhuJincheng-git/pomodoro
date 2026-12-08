/** Helpers for describing schedule segments in the UI. */
import type { MessageKey } from '@/i18n';
import type { SegmentKind } from '@/types/contract';

const LABEL_KEYS: Record<SegmentKind, MessageKey> = {
  focus: 'phase.focus',
  shortBreak: 'phase.shortBreak',
  longBreak: 'phase.longBreak',
};

export function segmentLabelKey(kind: SegmentKind): MessageKey {
  return LABEL_KEYS[kind];
}

export function isBreakKind(kind: SegmentKind): boolean {
  return kind !== 'focus';
}
