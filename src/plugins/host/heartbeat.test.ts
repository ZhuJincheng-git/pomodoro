import { describe, expect, it } from 'vitest';

import { nextHeartbeatDelayMs, shouldHeartbeat } from '@/plugins/host/heartbeat';
import type { PluginCode, PluginEntry } from '@/types/contract';

function plugin(code: PluginEntry['code']): PluginEntry {
  return {
    id: 'x.plugin',
    name: 'X',
    description: null,
    version: '1.0.0',
    author: null,
    kind: 'ambient',
    ambient: { noise: 'white', volume: 0 },
    dial: null,
    settings: [],
    code,
  };
}

const base: Omit<PluginCode, 'runtime' | 'heartbeat' | 'hooks'> = {
  entry: 'main.js',
  interpreter: null,
  args: [],
};

/** Deterministic random source for Box–Muller samples. */
function sequence(values: number[]): () => number {
  let index = 0;
  return () => values[Math.min(index++, values.length - 1)] ?? 0.5;
}

describe('shouldHeartbeat', () => {
  it('requires javascript code, a heartbeat spec and the hook', () => {
    expect(
      shouldHeartbeat(
        plugin({
          ...base,
          runtime: 'javascript',
          hooks: ['heartbeat'],
          heartbeat: {
            mode: 'periodic',
            intervalSec: 10,
            intervalSetting: null,
            meanSec: 0,
            stddevSec: 0,
            minSec: 0,
            maxSec: 0,
          },
        }),
      ),
    ).toBe(true);
    expect(
      shouldHeartbeat(
        plugin({ ...base, runtime: 'javascript', hooks: ['heartbeat'], heartbeat: null }),
      ),
    ).toBe(false);
    expect(
      shouldHeartbeat(
        plugin({
          ...base,
          runtime: 'javascript',
          hooks: [],
          heartbeat: {
            mode: 'periodic',
            intervalSec: 10,
            intervalSetting: null,
            meanSec: 0,
            stddevSec: 0,
            minSec: 0,
            maxSec: 0,
          },
        }),
      ),
    ).toBe(false);
    expect(shouldHeartbeat(plugin(null))).toBe(false);
  });
});

describe('nextHeartbeatDelayMs', () => {
  it('uses a fixed period in periodic mode', () => {
    const delay = nextHeartbeatDelayMs(
      plugin({
        ...base,
        runtime: 'javascript',
        hooks: ['heartbeat'],
        heartbeat: {
          mode: 'periodic',
          intervalSec: 90,
          intervalSetting: null,
          meanSec: 0,
          stddevSec: 0,
          minSec: 0,
          maxSec: 0,
        },
      }),
    );
    expect(delay).toBe(90_000);
  });

  it('prefers a valid numeric setting override for periodic heartbeats', () => {
    const entity = plugin({
      ...base,
      runtime: 'javascript',
      hooks: ['heartbeat'],
      heartbeat: {
        mode: 'periodic',
        intervalSec: 90,
        intervalSetting: 'intervalSec',
        meanSec: 0,
        stddevSec: 0,
        minSec: 0,
        maxSec: 0,
      },
    });
    expect(nextHeartbeatDelayMs(entity, Math.random, 42)).toBe(42_000);
  });

  it('clamps normally distributed samples into the configured bounds', () => {
    const entity = plugin({
      ...base,
      runtime: 'javascript',
      hooks: ['heartbeat'],
      heartbeat: {
        mode: 'normal',
        intervalSec: 0,
        intervalSetting: null,
        meanSec: 600,
        stddevSec: 120,
        minSec: 300,
        maxSec: 900,
      },
    });
    // u1 tiny with u2 = 0.5 gives a very negative z → clipped to the minimum.
    expect(nextHeartbeatDelayMs(entity, sequence([0.0001, 0.5]))).toBe(300_000);
    // u1 tiny with u2 = 0 gives z ≈ -4.29 → clipped to the maximum.
    expect(nextHeartbeatDelayMs(entity, sequence([0.0001, 0]))).toBe(900_000);
    // u1 = 0.5, u2 = 0.25 gives z = 0 → exactly the mean.
    expect(nextHeartbeatDelayMs(entity, sequence([0.5, 0.25]))).toBe(600_000);
  });
});
