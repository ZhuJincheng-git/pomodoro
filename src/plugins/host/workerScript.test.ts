import { describe, expect, it } from 'vitest';

import {
  isWorkerRpcMethod,
  isWorkerStorageKey,
  isWorkerStorageValue,
  sanitiseToastImage,
  WORKER_LIMITS,
  WORKER_RPC_METHODS,
  type PluginSettingsSnapshot,
} from '@/plugins/host/protocol';
import { buildWorkerScript } from '@/plugins/host/workerScript';

interface Harness {
  self: Record<string, unknown>;
  messages: Array<Record<string, unknown>>;
  orbit: {
    getSettings: () => unknown;
    on: (event: string, handler: (payload: unknown, event: string) => void) => void;
  };
  dispatch: (type: string, event: unknown) => void;
}

/** Run the generated wrapper against a fake worker global. */
function runWorker(pluginCode: string, initialSettings: PluginSettingsSnapshot = {}): Harness {
  const messages: Array<Record<string, unknown>> = [];
  const listeners = new Map<string, Array<(event: unknown) => void>>();
  const self: Record<string, unknown> = {
    postMessage: (message: unknown) => {
      messages.push(message as Record<string, unknown>);
    },
    addEventListener: (type: string, handler: (event: unknown) => void) => {
      const current = listeners.get(type) ?? [];
      current.push(handler);
      listeners.set(type, current);
    },
  };

  // eslint-disable-next-line @typescript-eslint/no-implied-eval -- exercise the generated worker script
  const run = new Function(
    'self',
    buildWorkerScript(pluginCode, 'com.example.test', initialSettings),
  ) as (workerSelf: Record<string, unknown>) => void;
  run(self);

  return {
    self,
    messages,
    orbit: self.orbit as Harness['orbit'],
    dispatch: (type, event) => {
      for (const handler of listeners.get(type) ?? []) {
        handler(event);
      }
    },
  };
}

describe('buildWorkerScript', () => {
  it('contains the documented orbit API surface', () => {
    const script = buildWorkerScript('', 'com.example.test', { volume: 40 });
    for (const fragment of [
      'previewCelebration: function',
      "rpc('toast'",
      "rpc('storage.get'",
      "rpc('storage.set'",
      "rpc('storage.delete'",
      "rpc('storage.list'",
      "rpc('storage.clear'",
      "rpc('celebration.preview'",
      "rpc('log'",
      'getSettings: function',
      'unhandledrejection',
      'RPC method is not allowed',
      'Object.defineProperty(self, ORBIT_GLOBAL',
      'com.example.test',
    ]) {
      expect(script).toContain(fragment);
    }
    expect(script).toContain('self.postMessage');
    expect(script).toContain('JSON.parse');
  });

  it('embeds the plugin id and initial settings snapshot', () => {
    const initial = { volume: 42, noise: 'pink' };
    const script = buildWorkerScript('', 'com.example.plugin', initial);
    expect(script).toContain('com.example.plugin');
    // The snapshot is double encoded so it lands inside `JSON.parse("...")`.
    expect(script).toContain(JSON.stringify(JSON.stringify(initial)));
  });

  it('keeps plugin source text verbatim (no template interpolation)', () => {
    const pluginCode = 'self.__template = `a${1 + 1}`;';
    const harness = runWorker(pluginCode);
    expect(harness.self.__template).toBe('a2');
  });

  it('rejects unknown RPC methods through the host whitelist', () => {
    expect(isWorkerRpcMethod('toast')).toBe(true);
    expect(isWorkerRpcMethod('storage.get')).toBe(true);
    expect(isWorkerRpcMethod('eval')).toBe(false);
    expect(isWorkerRpcMethod('storage.__proto__')).toBe(false);
    expect(isWorkerRpcMethod(42)).toBe(false);
    expect(WORKER_RPC_METHODS).toHaveLength(9);
  });
});

describe('generated worker', () => {
  it('posts an rpc message for orbit.toast', () => {
    const harness = runWorker("orbit.toast('hello', 'success');");
    expect(harness.messages[0]).toEqual({
      type: 'rpc',
      id: 1,
      method: 'toast',
      params: { message: 'hello', tone: 'success' },
    });
  });

  it('exposes the embedded settings snapshot synchronously', () => {
    const harness = runWorker('self.__settings = orbit.getSettings();', { volume: 42 });
    expect(harness.self.__settings).toEqual({ volume: 42 });
  });

  it('updates the settings snapshot from host messages', () => {
    const harness = runWorker('', { volume: 42 });
    harness.dispatch('message', { data: { type: 'settings', value: { volume: 11 } } });
    expect(harness.orbit.getSettings()).toEqual({ volume: 11 });
  });

  it('dispatches settings.changed to the plugin after a settings push', () => {
    const harness = runWorker(
      "self.__changes = []; orbit.on('settings.changed', function (payload, event) { self.__changes.push([payload, event]); });",
      { effect: 'fireworks' },
    );
    harness.dispatch('message', {
      data: { type: 'settings', value: { effect: 'classic-burst' } },
    });
    expect(harness.self.__changes).toEqual([
      [{ settings: { effect: 'classic-burst' } }, 'settings.changed'],
    ]);
  });

  it('delivers events only to the matching handlers', () => {
    const harness = runWorker(
      "orbit.on('focus.started', function (payload) { self.__payload = payload; });",
    );
    harness.dispatch('message', {
      data: { type: 'event', event: 'focus.started', payload: '{"remainingMs":100}' },
    });
    expect(harness.self.__payload).toEqual({ remainingMs: 100 });

    harness.dispatch('message', {
      data: { type: 'event', event: 'break.started', payload: '{}' },
    });
    expect(harness.self.__payload).toEqual({ remainingMs: 100 });
  });

  it('reports synchronous plugin errors to the host', () => {
    const harness = runWorker("throw new Error('boom');");
    expect(harness.messages).toContainEqual({ type: 'error', message: 'boom' });
  });

  it('reports unhandled rejections to the host', () => {
    const harness = runWorker('');
    harness.dispatch('unhandledrejection', { reason: new Error('nope') });
    expect(harness.messages).toContainEqual({ type: 'error', message: 'nope' });
  });

  it('resolves rpc calls when the host answers', () => {
    const harness = runWorker("orbit.log('hi');");
    // The wrapper assigned id 1 to the log call; answer it like the host would.
    harness.dispatch('message', { data: { type: 'rpc-result', id: 1, ok: true, value: null } });
    // No extra error was reported, so the promise resolved cleanly.
    expect(harness.messages.filter((message) => message.type === 'error')).toHaveLength(0);
  });
});

describe('worker protocol helpers', () => {
  it('bounds storage keys and values', () => {
    expect(isWorkerStorageKey('focus-count')).toBe(true);
    expect(isWorkerStorageKey('timer.count_1')).toBe(true);
    expect(isWorkerStorageKey('')).toBe(false);
    expect(isWorkerStorageKey('bad key')).toBe(false);
    expect(isWorkerStorageKey('UpperCase')).toBe(false);
    expect(isWorkerStorageKey('timer:count')).toBe(false);
    expect(isWorkerStorageKey('x'.repeat(WORKER_LIMITS.storageKey + 1))).toBe(false);
    expect(isWorkerStorageValue('{"a":1}')).toBe(true);
    expect(isWorkerStorageValue('x'.repeat(WORKER_LIMITS.storageValue + 1))).toBe(false);
    // Multi-byte characters count by their UTF-8 byte length.
    expect(isWorkerStorageValue('é'.repeat(WORKER_LIMITS.storageValue / 2 + 1))).toBe(false);
    expect(isWorkerStorageValue(42)).toBe(false);
  });

  it('only accepts bounded data-URL images', () => {
    expect(sanitiseToastImage('data:image/png;base64,AA')).toBe('data:image/png;base64,AA');
    expect(sanitiseToastImage('https://example.com/x.png')).toBeUndefined();
    expect(sanitiseToastImage('data:text/plain,hi')).toBeUndefined();
    expect(
      sanitiseToastImage(`data:image/png;base64,${'x'.repeat(WORKER_LIMITS.toastImage)}`),
    ).toBeUndefined();
  });
});
