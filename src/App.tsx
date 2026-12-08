import { useEffect } from 'react';

import { BootScreen } from '@/components/chrome/BootScreen';
import { WindowResizeEdges } from '@/components/chrome/WindowResizeEdges';
import { TitleBar } from '@/components/chrome/TitleBar';
import { ViewNav } from '@/components/chrome/ViewNav';
import { MiniView } from '@/components/mini/MiniView';
import { PluginHost } from '@/components/plugins/PluginHost';
import { PluginSettingsModal } from '@/components/plugins/PluginSettingsModal';
import { ShortcutsDialog } from '@/components/settings/ShortcutsDialog';
import { ToastHost } from '@/components/ui/ToastHost';
import { useAppBootstrap } from '@/hooks/useAppBootstrap';
import { useDocumentChrome } from '@/hooks/useDocumentChrome';
import { useKeyboardShortcuts } from '@/hooks/useKeyboardShortcuts';
import { useLastView } from '@/hooks/useLastView';
import { useStore } from '@/hooks/useStore';
import { I18nProvider } from '@/i18n';
import { cn } from '@/lib/cn';
import { initWindowController } from '@/lib/windowController';
import { usePluginRuntime } from '@/plugins/usePluginRuntime';
import { settingsStore } from '@/store/settings';
import { uiStore } from '@/store/ui';
import { HistoryView } from '@/views/HistoryView';
import { PluginsView } from '@/views/PluginsView';
import { SettingsView } from '@/views/SettingsView';
import { TimerView } from '@/views/TimerView';

function ViewSection({
  active,
  children,
  className,
}: {
  active: boolean;
  children: React.ReactNode;
  className?: string;
}): React.JSX.Element {
  return (
    <section
      className={cn('view', active && 'on', className)}
      aria-hidden={!active}
      inert={!active}
    >
      {children}
    </section>
  );
}

export function App(): React.JSX.Element {
  useAppBootstrap();

  const settings = useStore(settingsStore, (state) => state.settings);
  const ready = useStore(uiStore, (state) => state.ready);
  const error = useStore(uiStore, (state) => state.error);
  const view = useStore(uiStore, (state) => state.view);
  const mini = useStore(uiStore, (state) => state.mini);
  const fullscreen = useStore(uiStore, (state) => state.fullscreen);

  useDocumentChrome(settings);
  useKeyboardShortcuts();
  usePluginRuntime();
  useLastView();

  useEffect(() => {
    if (!ready) {
      return undefined;
    }
    let cancelled = false;
    let dispose: (() => void) | undefined;
    void initWindowController().then((disposeController) => {
      if (cancelled) {
        disposeController();
      } else {
        dispose = disposeController;
      }
    });
    return () => {
      cancelled = true;
      dispose?.();
    };
  }, [ready]);

  const language = settings?.language ?? 'en';

  return (
    <I18nProvider language={language}>
      <div
        className="app-root"
        data-mini={mini}
        data-fullscreen={fullscreen}
        data-tauri-drag-region={mini ? 'deep' : undefined}
      >
        <section
          className="window"
          data-mini={mini}
          data-fullscreen={fullscreen}
          aria-label="Orbit"
        >
          <TitleBar />
          <ViewNav />

          <div className="stagearea">
            <ViewSection active={view === 'timer'} className="view--timer">
              <TimerView active={view === 'timer' && !mini} />
            </ViewSection>
            {settings ? (
              <>
                <ViewSection active={view === 'plugins'}>
                  <PluginsView />
                </ViewSection>
                <ViewSection active={view === 'history'}>
                  <HistoryView />
                </ViewSection>
                <ViewSection active={view === 'settings'}>
                  <SettingsView />
                </ViewSection>
              </>
            ) : null}
          </div>

          <PluginHost />
          <PluginSettingsModal />
          <ShortcutsDialog />
          <MiniView />
          <WindowResizeEdges />
          <ToastHost />
          <BootScreen ready={ready} error={error} />
        </section>
      </div>
    </I18nProvider>
  );
}
