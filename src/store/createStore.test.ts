import { describe, expect, it, vi } from 'vitest';

import { createStore, shallowEqual } from '@/store/createStore';

describe('createStore', () => {
  it('returns the initial state', () => {
    const store = createStore({ count: 0 });
    expect(store.get()).toEqual({ count: 0 });
  });

  it('notifies subscribers on change and supports unsubscribe', () => {
    const store = createStore({ count: 0 });
    const listener = vi.fn();
    const unsubscribe = store.subscribe(listener);

    store.set({ count: 1 });
    expect(listener).toHaveBeenCalledTimes(1);

    unsubscribe();
    store.set({ count: 2 });
    expect(listener).toHaveBeenCalledTimes(1);
  });

  it('supports functional updates', () => {
    const store = createStore({ count: 0 });
    store.set((previous) => ({ count: previous.count + 1 }));
    expect(store.get().count).toBe(1);
  });

  it('ignores identical state objects so effects do not loop', () => {
    const initial = { count: 0 };
    const store = createStore(initial);
    const listener = vi.fn();
    store.subscribe(listener);
    store.set(initial);
    expect(listener).not.toHaveBeenCalled();
  });
});

describe('shallowEqual', () => {
  it('compares primitive fields', () => {
    expect(shallowEqual({ a: 1, b: 'x' }, { a: 1, b: 'x' })).toBe(true);
    expect(shallowEqual({ a: 1 }, { a: 2 })).toBe(false);
    expect(shallowEqual({ a: 1 }, { a: 1, b: 2 })).toBe(false);
  });
});
