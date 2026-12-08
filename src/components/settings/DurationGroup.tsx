/** Settings section: session length and focus rhythm (shared dropdown control). */
import { applySettings } from '@/components/settings/applySettings';
import { Dropdown, type DropdownOption } from '@/components/ui/Dropdown';
import { GroupHeading, SettingsRow } from '@/components/ui/SettingsRow';
import { useI18n } from '@/i18n';
import { RHYTHM_LABEL_KEYS, RHYTHM_ORDER, TOTAL_PRESETS } from '@/lib/constants';
import type { AppSettings, RhythmId } from '@/types/contract';

export interface DurationGroupProps {
  settings: AppSettings;
}

export function DurationGroup({ settings }: DurationGroupProps): React.JSX.Element {
  const { t } = useI18n();

  const totalOptions: DropdownOption[] = TOTAL_PRESETS.map((preset) => ({
    value: String(preset),
    label: `${preset} ${t('settings.minuteUnit')}`,
  }));
  const rhythmOptions: DropdownOption[] = RHYTHM_ORDER.map((rhythmId) => ({
    value: rhythmId,
    label: t(RHYTHM_LABEL_KEYS[rhythmId]),
  }));

  return (
    <div className="grp">
      <GroupHeading>{t('settings.duration')}</GroupHeading>

      <SettingsRow
        icon="clock"
        label={t('settings.total')}
        right={
          <Dropdown
            value={String(settings.totalMin)}
            options={totalOptions}
            ariaLabel={t('settings.total')}
            onChange={(value) => {
              void applySettings(t, { totalMin: Number(value) });
            }}
          />
        }
        title={t('settings.total')}
      />

      <SettingsRow
        icon="rhythm"
        label={t('settings.rhythm')}
        right={
          <Dropdown
            value={settings.rhythmId}
            options={rhythmOptions}
            ariaLabel={t('settings.rhythm')}
            onChange={(value) => {
              void applySettings(t, { rhythmId: value as RhythmId });
            }}
          />
        }
        title={t('settings.rhythm')}
      />
    </div>
  );
}
