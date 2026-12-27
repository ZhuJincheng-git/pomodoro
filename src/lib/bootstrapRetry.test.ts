import { describe, expect, it, vi } from 'vitest';

import { bootstrapWithRetry } from '@/lib/bootstrapRetry';

describe('bootstrapWithRetry', () => {
  it('returns immediately when the first attempt succeeds', async () => {
    const load = vi.fn().mockResolvedValue('ready');
    const wait = vi.fn().mockResolvedValue(undefined);

    await expect(bootstrapWithRetry(load, { wait })).resolves.toBe('ready');
    expect(load).toHaveBeenCalledTimes(1);
    expect(wait).not.toHaveBeenCalled();
  });

  it('retries transient failures and resolves once the state is ready', async () => {
    const load = vi
      .fn<() => Promise<string>>()
      .mockRejectedValueOnce(new Error('state not managed'))
      .mockRejectedValueOnce(new Error('state not managed'))
      .mockResolvedValue('ready');
    const wait = vi.fn().mockResolvedValue(undefined);
    const onRetry = vi.fn();

    await expect(bootstrapWithRetry(load, { delays: [10, 20, 30], wait, onRetry })).resolves.toBe(
      'ready',
    );
    expect(load).toHaveBeenCalledTimes(3);
    expect(onRetry).toHaveBeenCalledTimes(2);
    expect(wait.mock.calls).toEqual([[10], [20]]);
  });

  it('rethrows the last error after all attempts fail', async () => {
    const failure = new Error('still unavailable');
    const load = vi.fn<() => Promise<string>>().mockRejectedValue(failure);
    const wait = vi.fn().mockResolvedValue(undefined);

    await expect(bootstrapWithRetry(load, { delays: [10, 20], wait })).rejects.toBe(failure);
    expect(load).toHaveBeenCalledTimes(3);
  });

  it('stops retrying after cancellation', async () => {
    let cancelled = false;
    const load = vi.fn<() => Promise<string>>().mockImplementation(() => {
      cancelled = true;
      return Promise.reject(new Error('state not managed'));
    });
    const wait = vi.fn().mockResolvedValue(undefined);

    await expect(
      bootstrapWithRetry(load, { delays: [10, 20], wait, isCancelled: () => cancelled }),
    ).resolves.toBeNull();
    expect(load).toHaveBeenCalledTimes(1);
    expect(wait).not.toHaveBeenCalled();
  });
});
