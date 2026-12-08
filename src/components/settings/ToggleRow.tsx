import type { IconName } from '@/components/ui/Icon';
import { SettingsRow } from '@/components/ui/SettingsRow';
import { Switch } from '@/components/ui/Switch';
import { useI18n, type MessageKey } from '@/i18n';

export interface ToggleRowProps {
  icon: IconName;
  labelKey: MessageKey;
  checked: boolean;
  onToggle: () => void;
}

/**
 * A settings row whose whole surface toggles a switch, like the reference
 * design. Only the row's wrapper is clickable: the accessible control is the
 * switch (a button may not be nested inside another button), and the switch
 * stops propagation so a click on it is never applied twice.
 */
export function ToggleRow({
  icon,
  labelKey,
  checked,
  onToggle,
}: ToggleRowProps): React.JSX.Element {
  const { t } = useI18n();
  const label = t(labelKey);

  return (
    <div className="toggle-row" onClick={onToggle}>
      <SettingsRow
        icon={icon}
        label={label}
        right={<Switch checked={checked} onToggle={onToggle} label={label} />}
      />
    </div>
  );
}
