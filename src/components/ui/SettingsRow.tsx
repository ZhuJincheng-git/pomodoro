import type { ReactNode } from 'react';

import { Icon, type IconName } from '@/components/ui/Icon';

export interface SettingsRowProps {
  icon: IconName;
  label: string;
  /** Small trailing text value. */
  value?: ReactNode;
  /** Interactive control on the right (switch, stepper, swatches...). */
  right?: ReactNode;
  onClick?: () => void;
  title?: string;
  /** Indented variant used by the custom rhythm fields. */
  sub?: boolean;
  disabled?: boolean;
}

/**
 * One settings line. When `onClick` is given the whole row becomes a button so
 * the row can toggle a switch or cycle a value.
 */
export function SettingsRow({
  icon,
  label,
  value,
  right,
  onClick,
  title,
  sub = false,
  disabled = false,
}: SettingsRowProps): React.JSX.Element {
  const content = (
    <>
      {!sub && <Icon name={icon} className="ic" />}
      <span className="label">{label}</span>
      {value !== undefined && <span className="val">{value}</span>}
      {right}
    </>
  );

  if (!onClick) {
    return (
      <div className={sub ? 'row-item row-sub' : 'row-item'} title={title} aria-disabled={disabled}>
        {content}
      </div>
    );
  }

  return (
    <button
      type="button"
      className={sub ? 'row-item row-sub is-clickable' : 'row-item is-clickable'}
      onClick={onClick}
      title={title}
      disabled={disabled}
    >
      {content}
    </button>
  );
}

/** Section heading inside the settings sheets. */
export function GroupHeading({ children }: { children: ReactNode }): React.JSX.Element {
  return <div className="grp-h">{children}</div>;
}
