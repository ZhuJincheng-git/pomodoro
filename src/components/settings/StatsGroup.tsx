/** Settings section: statistics recording ("数据统计"). */
import { applySettings } from '@/components/settings/applySettings';
import { ToggleRow } from '@/components/settings/ToggleRow';
import { GroupHeading } from '@/components/ui/SettingsRow';
import { useI18n } from '@/i18n';
import type { AppSettings } from '@/types/contract';

export interface StatsGroupProps {
  settings: AppSettings;
}

export function StatsGroup({ settings }: StatsGroupProps): React.JSX.Element {
  const { t } = useI18n();

  return (
    <div className="grp">
      <GroupHeading>{t('settings.stats')}</GroupHeading>
      <ToggleRow
        icon="bars"
        labelKey="settings.stats"
        checked={settings.recordStats}
        onToggle={() => {
          void applySettings(t, { recordStats: !settings.recordStats });
        }}
      />
    </div>
  );
}
