/**
 * Boot sequence: load state from Rust, apply first-run defaults, wire events,
 * then reveal the window. The native window starts hidden (see
 * `tauri.conf.json`) so the user never sees an empty white frame.
 *
 * Only a failing `bootstrap` command is fatal. Side effects that are nice to
 * have (login item sync, plugin discovery, fitting the window to a small work
 * area) log a warning instead of blocking the whole app.
 */
import { useEffect } from 'react';

import type { UnlistenFn } from '@tauri-apps/api/event';

import { events } from '@/api/events';
import { ipc } from '@/api/ipc';
import { isAutostartEnabled, setAutostart } from '@/api/system';
import { fitWindowToMonitor, windowApi } from '@/api/window';
import { audio, chimeForCompletion } from '@/lib/audio';
import { bootstrapWithRetry } from '@/lib/bootstrapRetry';
import { detectLanguage, detectTheme } from '@/lib/platform';
import { handleUiCommand } from '@/lib/windowController';
import { translate } from '@/i18n';
import { deliverReminder } from '@/lib/reminder';
import { logFailure } from '@/lib/log';
import { refreshHistory, setSessions } from '@/store/history';
import { refreshPlugins } from '@/store/plugins';
import { patchSettings, setSettings, settingsStore } from '@/store/settings';
import { applySnapshot, applyTick } from '@/store/timer';
import { markReady, setFatalError, setView } from '@/store/ui';

async function syncAutostart(enabled: boolean): Promise<void> {
  try {
    const active = await isAutostartEnabled();
    if (enabled !== active) {
      await setAutostart(enabled);
    }
  } catch (error) {
    console.warn('[autostart] sync failed', error);
  }
}

function revealWindow(): void {
  // Two frames: let React commit the first paint before the window appears.
  requestAnimationFrame(() => {
    requestAnimationFrame(() => {
      void windowApi.show().catch((error: unknown) => {
        console.warn('[window] show failed', error);
      });
    });
  });
}

export function useAppBootstrap(): void {
  useEffect(() => {
    let disposed = false;
    const unlisteners: UnlistenFn[] = [];

    const boot = async (): Promise<void> => {
      try {
        // Tauri creates its windows before the setup hook manages AppState; on
        // a slow login the page can win that race. Retry briefly instead of
        // showing the fatal boot screen (the state is normally ready in <1s).
        const payload = await bootstrapWithRetry(() => ipc.bootstrap(), {
          isCancelled: () => disposed,
          onRetry: (error, attempt) => {
            console.warn(`[bootstrap] attempt ${attempt} failed; retrying`, error);
          },
        });
        if (disposed || !payload) {
          return;
        }

        setSettings(payload.settings);
        setSessions(payload.sessions);
        applySnapshot(payload.timer);
        setView(payload.settings.lastView);

        if (payload.firstRun) {
          await patchSettings({ language: detectLanguage(), theme: detectTheme() });
        }

        const settings = settingsStore.get().settings;
        if (settings) {
          await syncAutostart(settings.launchAtLogin);
        }

        // Plugin manifests are read from disk; a failure only means "no plugins".
        await refreshPlugins();

        // Shrink the configured window when the logical work area is smaller;
        // this happens before the window is revealed so there is no flicker.
        await fitWindowToMonitor().catch((error: unknown) => {
          console.warn('[window] could not fit the window to the monitor', error);
        });

        try {
          unlisteners.push(
            await events.onTimerSnapshot(applySnapshot),
            await events.onTimerTick(applyTick),
            await events.onSegmentCompleted((completed) => {
              const current = settingsStore.get().settings;
              if (current?.sound) {
                audio.playChime(
                  chimeForCompletion(completed.completedKind, completed.sessionComplete),
                );
              }
              if (current) {
                void deliverReminder(completed, current.reminderMode, current.language).catch(
                  (error: unknown) => {
                    logFailure('[reminder] delivery failed', error);
                  },
                );
              }
              void refreshHistory().catch((error: unknown) => {
                console.warn('[history] refresh failed', error);
              });
            }),
            await events.onSettingsChanged(setSettings),
            await events.onUiCommand(handleUiCommand),
          );
        } catch (error) {
          // Losing the live updates is bad but not fatal: commands still work.
          console.warn('[bootstrap] event subscription failed', error);
        }

        if (disposed) {
          return;
        }
        markReady();
        revealWindow();
      } catch (error) {
        logFailure('[bootstrap] failed', error);
        if (!disposed) {
          const language = settingsStore.get().settings?.language ?? detectLanguage();
          setFatalError(translate(language, 'error.bootstrap'));
          // Never leave the user with an invisible window on a fatal error.
          revealWindow();
        }
      }
    };

    void boot();

    return () => {
      disposed = true;
      unlisteners.forEach((unlisten) => {
        void Promise.resolve(unlisten());
      });
    };
  }, []);
}
