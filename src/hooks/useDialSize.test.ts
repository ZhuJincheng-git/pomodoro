import { describe, expect, it } from 'vitest';

import { solveDialSize } from '@/hooks/useDialSize';

describe('solveDialSize', () => {
  it('stays inside the supported dial range', () => {
    for (const [width, height] of [
      [320, 400],
      [600, 600],
      [860, 680],
      [1400, 1000],
    ] as const) {
      const size = solveDialSize(width, height);
      expect(size).toBeGreaterThanOrEqual(130);
      expect(size).toBeLessThanOrEqual(420);
    }
  });

  it('grows with the available space', () => {
    const compact = solveDialSize(400, 480);
    const roomy = solveDialSize(1200, 900);
    expect(roomy).toBeGreaterThan(compact);
  });

  it('never returns a fractional size', () => {
    expect(Number.isInteger(solveDialSize(733, 611))).toBe(true);
  });
});
