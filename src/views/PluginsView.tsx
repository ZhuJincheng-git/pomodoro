/** Plugins view: built-in plugins and third-party plugin manifests. */
import '@/styles/plugins.css';

import { useMemo, useState } from 'react';

import { TrustPluginDialog } from '@/components/plugins/TrustPluginDialog';
import { Icon } from '@/components/ui/Icon';
import { IconButton } from '@/components/ui/IconButton';
import { GroupHeading, SettingsRow } from '@/components/ui/SettingsRow';
import { Switch } from '@/components/ui/Switch';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { enableTrustedPlugin, openPluginsFolder, togglePlugin } from '@/plugins/actions';
import { buildPluginCatalog } from '@/plugins/catalog';
import { needsTrust } from '@/plugins/trust';
import type { PluginDefinition } from '@/plugins/types';
import { pluginsStore } from '@/store/plugins';
import { settingsStore } from '@/store/settings';
import { openPluginSettings } from '@/store/ui';

export function PluginsView(): React.JSX.Element | null {
  const { t, language } = useI18n();
  const settings = useStore(settingsStore, (state) => state.settings);
  const installed = useStore(pluginsStore, (state) => state.installed);
  const catalog = useMemo(
    () => buildPluginCatalog(installed, t, language),
    [installed, t, language],
  );
  /** Plugin awaiting the executable-code trust confirmation. */
  const [trustCandidate, setTrustCandidate] = useState<PluginDefinition | null>(null);

  if (!settings) {
    return null;
  }

  const isEnabled = (id: string): boolean => settings.plugins[id] === true;

  /** Enabling executable third-party plugins first asks for explicit trust. */
  const requestToggle = (plugin: PluginDefinition, enabled: boolean): void => {
    if (enabled && needsTrust(plugin, settings)) {
      setTrustCandidate(plugin);
      return;
    }
    void togglePlugin(plugin.id, enabled);
  };

  const confirmTrust = (): void => {
    const plugin = trustCandidate;
    setTrustCandidate(null);
    if (plugin) {
      void enableTrustedPlugin(plugin.id);
    }
  };

  const builtins = catalog.filter((plugin) => plugin.builtin);
  const thirdParty = catalog.filter((plugin) => !plugin.builtin);

  return (
    <>
      <div className="sheet">
        <div className="list">
          <div className="scol">
            <div className="grp">
              <GroupHeading>{t('plugins.builtin')}</GroupHeading>
              {builtins.map((plugin) => (
                <PluginRow
                  key={plugin.id}
                  plugin={plugin}
                  enabled={isEnabled(plugin.id)}
                  onToggle={(enabled) => {
                    requestToggle(plugin, enabled);
                  }}
                />
              ))}
            </div>

            <div className="grp">
              <GroupHeading>{t('plugins.installed')}</GroupHeading>
              {thirdParty.length === 0 ? (
                <p className="plugins-empty">{t('plugins.empty')}</p>
              ) : (
                thirdParty.map((plugin) => (
                  <PluginRow
                    key={plugin.id}
                    plugin={plugin}
                    enabled={isEnabled(plugin.id)}
                    onToggle={(enabled) => {
                      requestToggle(plugin, enabled);
                    }}
                  />
                ))
              )}
            </div>

            <div className="grp">
              <GroupHeading>{t('plugins.developer')}</GroupHeading>
              <SettingsRow
                icon="folder"
                label={t('plugins.openFolder')}
                onClick={() => void openPluginsFolder()}
                title={t('plugins.directory')}
              />
              <p className="plugins-hint">{t('plugins.installHint')}</p>
            </div>
          </div>
        </div>
      </div>

      {trustCandidate ? (
        <TrustPluginDialog
          pluginName={trustCandidate.name}
          author={trustCandidate.author}
          onCancel={() => {
            setTrustCandidate(null);
          }}
          onConfirm={confirmTrust}
        />
      ) : null}
    </>
  );
}

function PluginRow({
  plugin,
  enabled,
  onToggle,
}: {
  plugin: PluginDefinition;
  enabled: boolean;
  onToggle: (enabled: boolean) => void;
}): React.JSX.Element {
  const { t } = useI18n();
  const meta = [
    plugin.builtin ? t('plugins.builtin') : (plugin.author ?? plugin.kind),
    t('plugins.version', { version: plugin.version }),
  ].join(' · ');
  const toggle = (): void => {
    onToggle(!enabled);
  };

  return (
    <div className="row-item toggle-row" onClick={toggle} title={plugin.description ?? plugin.name}>
      <Icon name={plugin.icon} className="ic" />
      <span className="label">{plugin.name}</span>
      {plugin.code !== null ? (
        <span className="plugin-badge" title={t('plugins.executableHint')}>
          {t('plugins.executableBadge')}
        </span>
      ) : null}
      <span className="plugins-meta">{meta}</span>
      {plugin.settings.length > 0 ? (
        <span className="plugin-gear" onClick={(event) => event.stopPropagation()}>
          <IconButton
            label={`${t('plugins.settings')} · ${plugin.name}`}
            onClick={() => openPluginSettings(plugin.id)}
            className="plugin-gear-btn"
          >
            <Icon name="settings" />
          </IconButton>
        </span>
      ) : null}
      <Switch checked={enabled} onToggle={toggle} label={plugin.name} />
    </div>
  );
}
