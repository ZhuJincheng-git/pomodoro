/** Keyboard shortcut settings dialog: rebind the nine global actions. */
import '@/styles/shortcuts.css';

import { useEffect, useState } from 'react';

import { Icon } from '@/components/ui/Icon';
import { Modal } from '@/components/ui/Modal';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import {
  SHORTCUT_DEFINITIONS,
  defaultShortcutBindings,
  formatShortcutCode,
  isBindableShortcutCode,
  resolveShortcutBindings,
  type ShortcutAction,
  type ShortcutBindings,
} from '@/lib/shortcuts';
import { patchSettings, settingsStore } from '@/store/settings';
import { closeShortcuts, pushToast, uiStore } from '@/store/ui';

export function ShortcutsDialog(): React.JSX.Element | null {
  const { t } = useI18n();
  const open = useStore(uiStore, (state) => state.shortcutsOpen);
  const settings = useStore(settingsStore, (state) => state.settings);
  const [capturing, setCapturing] = useState<ShortcutAction | null>(null);
  const [error, setError] = useState<string | null>(null);

  const bindings = resolveShortcutBindings(settings?.shortcuts);

  useEffect(() => {
    if (!capturing) {
      return undefined;
    }
    const handleKeyDown = (event: KeyboardEvent): void => {
      event.preventDefault();
      event.stopImmediatePropagation();
      event.stopPropagation();
      if (event.repeat) {
        return;
      }
      if (event.key === 'Escape') {
        setCapturing(null);
        setError(null);
        return;
      }
      if (event.metaKey || event.ctrlKey || event.altKey) {
        setError(t('shortcuts.modifier'));
        return;
      }
      if (!isBindableShortcutCode(event.code)) {
        setError(t('shortcuts.invalidKey'));
        return;
      }
      const conflict = SHORTCUT_DEFINITIONS.find(
        (definition) =>
          definition.action !== capturing && bindings[definition.action] === event.code,
      );
      if (conflict) {
        setError(t('shortcuts.conflict', { action: t(conflict.labelKey) }));
        return;
      }
      const next: ShortcutBindings = { ...bindings, [capturing]: event.code };
      setCapturing(null);
      setError(null);
      void patchSettings({ shortcuts: { ...next } }).catch((failure: unknown) => {
        console.error('[shortcuts] could not save shortcuts', failure);
        pushToast(t('toast.settingsFailed'), 'error');
      });
    };
    window.addEventListener('keydown', handleKeyDown, true);
    return () => {
      window.removeEventListener('keydown', handleKeyDown, true);
    };
  }, [bindings, capturing, t]);

  if (!open || !settings) {
    return null;
  }

  // A close while capturing must also clear the capture state.
  const close = (): void => {
    setCapturing(null);
    setError(null);
    closeShortcuts();
  };

  const reset = (): void => {
    setCapturing(null);
    setError(null);
    void patchSettings({ shortcuts: defaultShortcutBindings() }).catch((failure: unknown) => {
      console.error('[shortcuts] could not reset shortcuts', failure);
      pushToast(t('toast.settingsFailed'), 'error');
    });
  };

  return (
    <Modal title={t('shortcuts.title')} onClose={close} className="shortcuts-modal">
      <div className="shortcuts-body">
        <p className="shortcuts-hint">{t('shortcuts.hint')}</p>
        <div className="shortcuts-list">
          {SHORTCUT_DEFINITIONS.map((definition) => {
            const label = t(definition.labelKey);
            const isCapturing = capturing === definition.action;
            return (
              <div className="shortcut-row" key={definition.action}>
                <Icon name={definition.icon} className="shortcut-icon" />
                <span className="shortcut-label">{label}</span>
                <button
                  type="button"
                  className={isCapturing ? 'shortcut-key is-capturing' : 'shortcut-key'}
                  aria-label={
                    isCapturing
                      ? t('shortcuts.pressKey')
                      : `${label}: ${formatShortcutCode(bindings[definition.action])}`
                  }
                  aria-pressed={isCapturing}
                  onClick={() => {
                    setCapturing(isCapturing ? null : definition.action);
                    setError(null);
                  }}
                >
                  {isCapturing
                    ? t('shortcuts.pressKey')
                    : formatShortcutCode(bindings[definition.action])}
                </button>
              </div>
            );
          })}
          <div className="shortcut-row shortcut-row-fixed">
            <Icon name="maximize" className="shortcut-icon" />
            <span className="shortcut-label">{t('shortcuts.exit')}</span>
            <span className="shortcut-fixed">{t('shortcuts.fixed')} · Esc</span>
          </div>
        </div>
        {error ? (
          <p className="shortcuts-error" role="alert">
            {error}
          </p>
        ) : null}
        <div className="shortcuts-footer">
          <button type="button" className="shortcuts-reset" onClick={reset}>
            {t('shortcuts.reset')}
          </button>
          <button type="button" className="shortcuts-restore" onClick={close}>
            {t('common.close')}
          </button>
        </div>
      </div>
    </Modal>
  );
}
