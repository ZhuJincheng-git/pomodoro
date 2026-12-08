/** Settings section: behaviour switches, including the native side effects. */
import { applySettings } from '@/components/settings/applySettings';
import { ToggleRow } from '@/components/settings/ToggleRow';
import { Dropdown, type DropdownOption } from '@/components/ui/Dropdown';
import { GroupHeading, SettingsRow } from '@/components/ui/SettingsRow';
import { useI18n } from '@/i18n';
import { ensureNotificationPermission, setAutostart } from '@/api/system';
import { openShortcuts, pushToast } from '@/store/ui';
import type { AppSettings, ReminderMode } from '@/types/contract';

export interface BehaviorGroupProps {
  settings: AppSettings;
}

export function BehaviorGroup({ settings }: BehaviorGroupProps): React.JSX.Element {
  const { t } = useI18n();

  const reminderOptions: DropdownOption[] = [
    {
      value: 'system',
      label: t('reminder.system'),
      icon: 'bell',
      description: t('reminder.systemHint'),
    },
    {
      value: 'toast',
      label: t('reminder.toast'),
      icon: 'info',
      description: t('reminder.toastHint'),
    },
    {
      value: 'enhanced',
      label: t('reminder.enhanced'),
      icon: 'maximize',
      description: t('reminder.enhancedHint'),
    },
  ];

  const toggle = (patch: Partial<AppSettings>): void => {
    void applySettings(t, patch);
  };

  const changeReminderMode = (mode: ReminderMode): void => {
    void (async () => {
      if (mode === 'system') {
        let granted = false;
        try {
          granted = await ensureNotificationPermission();
        } catch (error) {
          console.error('[settings] notification permission failed', error);
        }
        if (!granted) {
          pushToast(t('toast.notifyDenied'), 'error');
          return;
        }
      }
      await applySettings(t, { reminderMode: mode });
    })();
  };

  const toggleLaunchAtLogin = (): void => {
    const next = !settings.launchAtLogin;
    void (async () => {
      try {
        await setAutostart(next);
      } catch (error) {
        console.error('[settings] could not update autostart', error);
        pushToast(t('toast.autostartFailed'), 'error');
        return;
      }
      await applySettings(t, { launchAtLogin: next });
    })();
  };

  return (
    <div className="grp">
      <GroupHeading>{t('settings.behavior')}</GroupHeading>

      <ToggleRow
        icon="play"
        labelKey="settings.autoBreak"
        checked={settings.autoStartBreaks}
        onToggle={() => {
          toggle({ autoStartBreaks: !settings.autoStartBreaks });
        }}
      />
      <ToggleRow
        icon="next"
        labelKey="settings.autoFocus"
        checked={settings.autoStartFocus}
        onToggle={() => {
          toggle({ autoStartFocus: !settings.autoStartFocus });
        }}
      />
      <SettingsRow
        icon="bell"
        label={t('settings.reminder')}
        title={t('settings.reminder')}
        right={
          <Dropdown
            value={settings.reminderMode}
            options={reminderOptions}
            ariaLabel={t('settings.reminder')}
            onChange={(value) => {
              changeReminderMode(value as ReminderMode);
            }}
          />
        }
      />
      <ToggleRow
        icon="volume"
        labelKey="settings.sound"
        checked={settings.sound}
        onToggle={() => {
          toggle({ sound: !settings.sound });
        }}
      />
      <ToggleRow
        icon="power"
        labelKey="settings.launch"
        checked={settings.launchAtLogin}
        onToggle={toggleLaunchAtLogin}
      />
      <SettingsRow
        icon="keyboard"
        label={t('settings.shortcuts')}
        title={t('settings.shortcuts')}
        onClick={openShortcuts}
      />
    </div>
  );
}
