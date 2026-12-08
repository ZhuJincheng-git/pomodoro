/**
 * Settings dialog for plugins that declare a settings schema.
 *
 * The dialog is generic: it renders the manifest schema with the shared controls
 * and writes values back into `AppSettings.pluginSettings` through the optimistic
 * settings patch, so every plugin (built-in or third-party) behaves identically.
 */
import { useMemo } from 'react';

import { PluginSettingControl } from '@/components/plugins/PluginSettingControl';
import { Modal } from '@/components/ui/Modal';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { toastMessage } from '@/lib/actions';
import { buildPluginCatalog } from '@/plugins/catalog';
import { resolvePluginConfig } from '@/plugins/config';
import { pluginsStore } from '@/store/plugins';
import { patchSettings, settingsStore } from '@/store/settings';
import { closePluginSettings, uiStore } from '@/store/ui';
import type { PluginSettingValue } from '@/types/contract';

export function PluginSettingsModal(): React.JSX.Element | null {
  const { t, language } = useI18n();
  const openId = useStore(uiStore, (state) => state.pluginSettingsId);
  const settings = useStore(settingsStore, (state) => state.settings);
  const installed = useStore(pluginsStore, (state) => state.installed);
  const catalog = useMemo(
    () => buildPluginCatalog(installed, t, language),
    [installed, t, language],
  );

  const plugin = openId ? catalog.find((candidate) => candidate.id === openId) : undefined;
  if (!openId || !settings || !plugin) {
    return null;
  }

  const stored = settings.pluginSettings[plugin.id] ?? {};
  const config = resolvePluginConfig(plugin.settings, stored);

  const update = (key: string, value: PluginSettingValue): void => {
    const nextStored = { ...stored, [key]: value };
    void patchSettings({
      pluginSettings: { ...settings.pluginSettings, [plugin.id]: nextStored },
    }).catch((error: unknown) => {
      console.error('[plugins] could not save plugin settings', error);
      toastMessage('toast.settingsFailed', undefined, 'error');
    });
  };

  return (
    <Modal title={plugin.name} onClose={closePluginSettings} className="plugin-settings-modal">
      <div className="plugin-settings">
        {plugin.settings.map((setting) => (
          <PluginSettingControl
            key={setting.key}
            setting={setting}
            value={config[setting.key] ?? setting.default}
            label={`${plugin.name} · ${plugin.settingLabels[setting.key] ?? setting.key}`}
            onChange={(value) => {
              update(setting.key, value);
            }}
          />
        ))}
      </div>
    </Modal>
  );
}
