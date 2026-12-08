import { describe, expect, it } from 'vitest';

import { chimeForCompletion } from '@/lib/audio';

describe('chimeForCompletion', () => {
  it('plays the celebratory chime when the whole session finishes', () => {
    expect(chimeForCompletion('shortBreak', true)).toBe('sessionDone');
    expect(chimeForCompletion('focus', true)).toBe('sessionDone');
  });

  it('uses a focus chime after a focus segment', () => {
    expect(chimeForCompletion('focus', false)).toBe('focusDone');
  });

  it('uses a break chime after break segments', () => {
    expect(chimeForCompletion('shortBreak', false)).toBe('breakDone');
    expect(chimeForCompletion('longBreak', false)).toBe('breakDone');
  });
});
