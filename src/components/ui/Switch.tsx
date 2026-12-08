import type { MouseEvent } from 'react';

export interface SwitchProps {
  checked: boolean;
  onToggle: () => void;
  label: string;
  disabled?: boolean;
}

/** Accessible switch used across the settings rows. */
export function Switch({
  checked,
  onToggle,
  label,
  disabled = false,
}: SwitchProps): React.JSX.Element {
  const handleClick = (event: MouseEvent<HTMLButtonElement>): void => {
    // The surrounding row also toggles the setting; stop the double toggle.
    event.stopPropagation();
    onToggle();
  };

  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className="sw"
      disabled={disabled}
      onClick={handleClick}
    >
      <i />
    </button>
  );
}
