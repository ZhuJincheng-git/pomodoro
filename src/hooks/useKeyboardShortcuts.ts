/** Global keyboard shortcuts. Documented in docs/USER-GUIDE.md. */
import { useEffect } from 'react';

import { runAction } from '@/lib/actions';
import { resolveShortcutBindings, shortcutActionForCode } from '@/lib/shortcuts';
import { exitFullscreen, exitMini, toggleMini } from '@/lib/windowController';
import { settingsStore } from '@/store/settings';
import { timerActions } from '@/store/timer';
import { setView, uiStore } from '@/store/ui';

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  return (
    target.tagName === 'INPUT' ||
    target.tagName === 'TEXTAREA' ||
    target.tagName === 'SELECT' ||
    target.isContentEditable
  );
}

export function useKeyboardShortcuts(): void {
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent): void => {
      if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }
      if (isTypingTarget(event.target)) {
        return;
      }
      const ui = uiStore.get();
      if (ui.shortcutsOpen) {
        return;
      }

      if (event.key === 'Escape') {
        if (ui.fullscreen) {
          event.preventDefault();
          void exitFullscreen();
        } else if (ui.mini) {
          event.preventDefault();
          void exitMini();
        }
        return;
      }

      if (event.code === 'Space' && event.target instanceof HTMLElement) {
        // Let a focused button activate itself instead of double-toggling.
        if (event.target.closest('button')) {
          return;
        }
      }

      const bindings = resolveShortcutBindings(settingsStore.get().settings?.shortcuts);
      const action = shortcutActionForCode(bindings, event.code);
      if (!action) {
        return;
      }
      event.preventDefault();
      switch (action) {
        case 'toggle':
          runAction(() => timerActions.toggle());
          break;
        case 'reset':
          runAction(() => timerActions.reset());
          break;
        case 'next':
          runAction(() => timerActions.next());
          break;
        case 'prev':
          runAction(() => timerActions.prev());
          break;
        case 'viewTimer':
          setView('timer');
          break;
        case 'viewPlugins':
          setView('plugins');
          break;
        case 'viewHistory':
          setView('history');
          break;
        case 'viewSettings':
          setView('settings');
          break;
        case 'mini':
          void toggleMini();
          break;
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => {
      window.removeEventListener('keydown', handleKeyDown);
    };
  }, []);
}
