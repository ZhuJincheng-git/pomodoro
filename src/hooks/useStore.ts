import { useCallback, useRef, useSyncExternalStore } from 'react';

import type { Store } from '@/store/createStore';

/**
 * Subscribe to a slice of an external store.
 *
 * Selector results are cached per store state and compared with `isEqual`, which
 * keeps `useSyncExternalStore` from re-rendering on unrelated changes and
 * prevents the "getSnapshot should be cached" pitfall.
 */
export function useStore<T, U>(
  store: Store<T>,
  selector: (state: T) => U,
  isEqual: (a: U, b: U) => boolean = Object.is,
): U {
  const cache = useRef<{ state: T; value: U } | null>(null);

  const getSnapshot = useCallback((): U => {
    const state = store.get();
    const cached = cache.current;
    if (cached && Object.is(cached.state, state)) {
      return cached.value;
    }
    const value = selector(state);
    if (cached && isEqual(cached.value, value)) {
      cache.current = { state, value: cached.value };
      return cached.value;
    }
    cache.current = { state, value };
    return value;
  }, [store, selector, isEqual]);

  const subscribe = useCallback((listener: () => void) => store.subscribe(listener), [store]);

  return useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
}
