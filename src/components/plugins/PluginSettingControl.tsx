/**
 * Shared controls for plugin settings.
 *
 * The plugin manifest only describes a parameter (`select` / `dropdown` /
 * `number` / `toggle` / `text` / `color` / `image`); every plugin reuses these
 * controls so the settings dialog stays visually identical to the rest of the
 * app. Text is kept to a minimum: rows are led by an icon and the control
 * itself communicates the current value.
 */
import { useState, type ChangeEvent } from 'react';

import { Dropdown } from '@/components/ui/Dropdown';
import { Icon } from '@/components/ui/Icon';
import { ImagePicker } from '@/components/ui/ImagePicker';
import { Switch } from '@/components/ui/Switch';
import { TextField } from '@/components/ui/TextField';
import { useI18n } from '@/i18n';
import { cn } from '@/lib/cn';
import { pluginIcon } from '@/plugins/icons';
import type { PluginSetting, PluginSettingValue } from '@/types/contract';

export interface PluginSettingControlProps {
  setting: PluginSetting;
  value: PluginSettingValue;
  label: string;
  onChange: (value: PluginSettingValue) => void;
}

/** Renders one schema-driven control row. */
export function PluginSettingControl({
  setting,
  value,
  label,
  onChange,
}: PluginSettingControlProps): React.JSX.Element {
  return (
    <div className="plugin-setting">
      <Icon name={pluginIcon(setting.icon)} className="plugin-setting-icon" />
      <SettingInput setting={setting} value={value} label={label} onChange={onChange} />
    </div>
  );
}

function SettingInput({
  setting,
  value,
  label,
  onChange,
}: PluginSettingControlProps): React.JSX.Element {
  const { t } = useI18n();

  switch (setting.type) {
    case 'select':
      return (
        <div className="chip-select" role="group" aria-label={label}>
          {setting.options.map((option) => {
            const selected = option.value === value;
            return (
              <button
                key={option.value}
                type="button"
                className={cn('chip-option', selected && 'is-on')}
                aria-pressed={selected}
                aria-label={option.label}
                title={option.label}
                onClick={() => {
                  onChange(option.value);
                }}
              >
                {option.icon ? (
                  <Icon name={pluginIcon(option.icon)} className="chip-option-icon" />
                ) : null}
                <span>{option.label}</span>
              </button>
            );
          })}
        </div>
      );
    case 'dropdown': {
      const current = typeof value === 'string' ? value : setting.default;
      return (
        <Dropdown
          className="plugin-setting-dropdown"
          value={current}
          ariaLabel={label}
          options={setting.options.map((option) => ({
            value: option.value,
            label: option.label,
            icon: option.icon ? pluginIcon(option.icon) : undefined,
          }))}
          onChange={onChange}
        />
      );
    }
    case 'number': {
      const current = typeof value === 'number' ? value : setting.default;
      const handleChange = (event: ChangeEvent<HTMLInputElement>): void => {
        onChange(Number(event.currentTarget.value));
      };
      return (
        <div className="plugin-range">
          <input
            className="range-input"
            type="range"
            min={setting.min}
            max={setting.max}
            step={setting.step}
            value={current}
            aria-label={label}
            onChange={handleChange}
          />
          <span className="range-value">{current}</span>
        </div>
      );
    }
    case 'toggle':
      return (
        <Switch
          checked={value === true}
          label={label}
          onToggle={() => {
            onChange(!(value === true));
          }}
        />
      );
    case 'text': {
      const current = typeof value === 'string' ? value : setting.default;
      return (
        <TextSettingInput
          // Remount when the persisted value changes from outside so the local
          // draft always starts from the stored string.
          key={current}
          setting={setting}
          value={current}
          label={label}
          onChange={onChange}
        />
      );
    }
    case 'color': {
      const current = typeof value === 'string' ? value : setting.default;
      const handleChange = (event: ChangeEvent<HTMLInputElement>): void => {
        onChange(event.currentTarget.value);
      };
      return (
        <label className="colour-input" style={{ backgroundColor: current }} title={label}>
          <input type="color" value={current} aria-label={label} onChange={handleChange} />
        </label>
      );
    }
    case 'image': {
      const current = typeof value === 'string' ? value : setting.default;
      return (
        <ImagePicker
          className="plugin-setting-image"
          value={current}
          ariaLabel={t('plugins.imageAria')}
          options={setting.options.map((option) => ({
            value: option.value,
            label: option.label,
            image: option.image,
          }))}
          onChange={onChange}
        />
      );
    }
  }
}

/** Text rows keep a local draft and persist on blur/Enter (no per-keystroke IPC). */
function TextSettingInput({
  setting,
  value,
  label,
  onChange,
}: {
  setting: Extract<PluginSetting, { type: 'text' }>;
  value: PluginSettingValue;
  label: string;
  onChange: (value: PluginSettingValue) => void;
}): React.JSX.Element {
  const { t } = useI18n();
  const [draft, setDraft] = useState(typeof value === 'string' ? value : setting.default);

  return (
    <TextField
      className="plugin-setting-text"
      value={draft}
      maxLength={setting.maxLength}
      placeholder={t('plugins.textPlaceholder')}
      ariaLabel={label}
      onChange={setDraft}
      onCommit={(next) => {
        onChange(next);
      }}
    />
  );
}
