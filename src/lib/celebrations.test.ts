import { describe, expect, it, vi } from 'vitest';

import {
  CELEBRATION_EFFECTS,
  CELEBRATION_PRESETS,
  CELEBRATION_RANDOM,
  isCelebrationPreset,
  resolveCelebrationPreset,
} from '@/lib/celebrations';

describe('celebration presets', () => {
  it('exposes the 14 demo effects plus the random selector', () => {
    expect(CELEBRATION_EFFECTS).toHaveLength(14);
    expect(CELEBRATION_PRESETS).toHaveLength(15);
    expect(new Set(CELEBRATION_PRESETS).size).toBe(15);
    expect(CELEBRATION_PRESETS[0]).toBe(CELEBRATION_RANDOM);
  });

  it('validates preset ids exactly', () => {
    expect(isCelebrationPreset('random')).toBe(true);
    expect(isCelebrationPreset('classic-burst')).toBe(true);
    expect(isCelebrationPreset('Classic-Burst')).toBe(false);
    expect(isCelebrationPreset('heart-celebration')).toBe(false);
    expect(isCelebrationPreset('emoji-festival')).toBe(false);
    expect(isCelebrationPreset('')).toBe(false);
    expect(isCelebrationPreset(42)).toBe(false);
  });

  it('keeps a fixed effect untouched', () => {
    expect(resolveCelebrationPreset('fireworks')).toBe('fireworks');
  });

  it('resolves random to one concrete effect', () => {
    vi.spyOn(Math, 'random').mockReturnValue(0);
    expect(resolveCelebrationPreset('random')).toBe(CELEBRATION_EFFECTS[0]?.id);
    vi.restoreAllMocks();
  });
});
