import { windowApi } from '@/api/window';
import { Icon, OrbitMark } from '@/components/ui/Icon';
import { IconButton } from '@/components/ui/IconButton';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { toggleFullscreen, toggleMini } from '@/lib/windowController';
import { uiStore } from '@/store/ui';

/** Custom title bar: brand, mini view, fullscreen, minimize and close. */
export function TitleBar(): React.JSX.Element {
  const { t } = useI18n();
  const mini = useStore(uiStore, (state) => state.mini);
  const fullscreen = useStore(uiStore, (state) => state.fullscreen);

  return (
    <header className="rail">
      <div className="brand">
        <OrbitMark className="brand-mark" />
        <span className="brand-name">{t('app.name')}</span>
      </div>

      {/* Dedicated drag strip: the drag region must not wrap the window buttons
          or it would swallow their clicks. */}
      <div
        className="rail-drag"
        data-tauri-drag-region
        aria-hidden="true"
        onDoubleClick={() => {
          void toggleMini();
        }}
      />

      <div className="rail-actions">
        <IconButton
          label={mini ? t('window.normal') : t('window.mini')}
          onClick={() => {
            void toggleMini();
          }}
        >
          <Icon name={mini ? 'expand' : 'collapse'} />
        </IconButton>
        <IconButton
          label={fullscreen ? t('window.exitFullscreen') : t('window.fullscreen')}
          active={fullscreen}
          onClick={() => {
            void toggleFullscreen();
          }}
        >
          <Icon name={fullscreen ? 'compress' : 'maximize'} />
        </IconButton>
        <span className="rail-sep" />
        <IconButton
          label={t('window.minimize')}
          onClick={() => {
            void windowApi.minimize();
          }}
        >
          <Icon name="minimize" />
        </IconButton>
        <IconButton
          label={t('window.close')}
          danger
          onClick={() => {
            // The Rust core hides the window to the tray instead of exiting.
            void windowApi.close();
          }}
        >
          <Icon name="close" />
        </IconButton>
      </div>
    </header>
  );
}
