/**
 * Remember the last opened view and restore it on the next launch.
 *
 * The view is a user preference, so it lives in the Rust-persisted settings like
 * the theme and language. Writing is debounced by the store's write sequence
 * and skipped when nothing changed.
 */
import { useEffect } from 'react';

import { patchSettings, settingsStore } from '@/store/settings';
import { uiStore } from '@/store/ui';

export function useLastView(): void {
  useEffect(() => {
    const unsubscribe = uiStore.subscribe(() => {
      const { view } = uiStore.get();
      const settings = settingsStore.get().settings;
      if (!settings || settings.lastView === view) {
        return;
      }
      void patchSettings({ lastView: view }).catch((error: unknown) => {
        console.warn('[ui] could not persist the last view', error);
      });
    });
    return unsubscribe;
  }, []);
}
