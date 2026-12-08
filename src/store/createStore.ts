/**
 * A tiny external store.
 *
 * Why not a state library? The app has a handful of independent state slices
 * and a 5 Hz timer tick. A ~30 line store with `useSyncExternalStore` gives
 * fine-grained subscriptions and zero dependencies, which keeps both the bundle
 * and the mental model small.
 */
export interface Store<T> {
  get(): T;
  set(updater: T | ((previous: T) => T)): void;
  subscribe(listener: () => void): () => void;
}

export function createStore<T>(initialState: T): Store<T> {
  let state = initialState;
  const listeners = new Set<() => void>();

  return {
    get: () => state,
    set: (updater) => {
      const next = typeof updater === 'function' ? (updater as (previous: T) => T)(state) : updater;
      if (Object.is(next, state)) {
        return;
      }
      state = next;
      listeners.forEach((listener) => {
        listener();
      });
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
  };
}

/** Shallow equality helper for selectors that return small objects. */
export function shallowEqual<T extends Record<string, unknown>>(a: T, b: T): boolean {
  if (Object.is(a, b)) {
    return true;
  }
  const keysA = Object.keys(a);
  if (keysA.length !== Object.keys(b).length) {
    return false;
  }
  return keysA.every((key) => Object.is(a[key], b[key]));
}
