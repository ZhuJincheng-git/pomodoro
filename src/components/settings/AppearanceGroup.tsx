/** Settings section: appearance (theme and language, shared dropdown control). */
import { applySettings } from '@/components/settings/applySettings';
import { Dropdown, type DropdownOption } from '@/components/ui/Dropdown';
import { GroupHeading, SettingsRow } from '@/components/ui/SettingsRow';
import { useI18n } from '@/i18n';
import { THEME_LABEL_KEYS, THEME_ORDER } from '@/lib/constants';
import type { AppSettings, LanguageId, ThemeId } from '@/types/contract';

export interface AppearanceGroupProps {
  settings: AppSettings;
}

export function AppearanceGroup({ settings }: AppearanceGroupProps): React.JSX.Element {
  const { t } = useI18n();

  const themeOptions: DropdownOption[] = THEME_ORDER.map((themeId) => ({
    value: themeId,
    label: t(THEME_LABEL_KEYS[themeId]),
    icon: 'palette',
  }));
  const languageOptions: DropdownOption[] = [
    { value: 'zh', label: t('language.zh') },
    { value: 'en', label: t('language.en') },
  ];

  return (
    <div className="grp">
      <GroupHeading>{t('settings.appearance')}</GroupHeading>

      <SettingsRow
        icon="palette"
        label={t('settings.theme')}
        right={
          <Dropdown
            value={settings.theme}
            options={themeOptions}
            ariaLabel={t('settings.theme')}
            onChange={(value) => {
              void applySettings(t, { theme: value as ThemeId });
            }}
          />
        }
        title={t('settings.theme')}
      />

      <SettingsRow
        icon="globe"
        label={t('settings.language')}
        right={
          <Dropdown
            value={settings.language}
            options={languageOptions}
            ariaLabel={t('settings.language')}
            onChange={(value) => {
              void applySettings(t, { language: value as LanguageId });
            }}
          />
        }
        title={t('settings.language')}
      />
    </div>
  );
}
