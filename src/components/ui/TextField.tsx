/**
 * Minimal single-line text input used by plugin `text` settings and by the app
 * settings pages.
 *
 * The component is controlled: callers own the value (a plugin settings row
 * keeps a draft and persists it on commit) and `onChange` fires on every
 * keystroke for live previews. `onCommit` fires on blur or Enter. No visible
 * label is rendered; the caller supplies `ariaLabel` and an optional
 * placeholder. The input is flat (bottom border only) and a subtle character
 * counter appears only for short `maxLength` values close to the limit.
 */
import { useRef } from 'react';

import { cn } from '@/lib/cn';

export interface TextFieldProps {
  value: string;
  onChange: (value: string) => void;
  maxLength: number;
  placeholder?: string;
  ariaLabel: string;
  /** Called on blur or Enter with the current value. */
  onCommit?: (value: string) => void;
  className?: string;
}

/** Show the counter only when the input is short enough to care about it. */
const COUNTER_MAX_LENGTH = 200;
const COUNTER_REMAINING = 10;

export function TextField({
  value,
  onChange,
  maxLength,
  placeholder,
  ariaLabel,
  onCommit,
  className,
}: TextFieldProps): React.JSX.Element {
  const dirtyRef = useRef(false);

  const commit = (): void => {
    if (!dirtyRef.current) {
      return;
    }
    dirtyRef.current = false;
    onCommit?.(value);
  };

  const showCounter =
    maxLength > 0 &&
    maxLength <= COUNTER_MAX_LENGTH &&
    maxLength - value.length <= COUNTER_REMAINING;

  return (
    <div className={cn('tf', className)}>
      <input
        className="tf-input"
        type="text"
        value={value}
        maxLength={maxLength}
        placeholder={placeholder}
        aria-label={ariaLabel}
        spellCheck={false}
        onChange={(event) => {
          dirtyRef.current = true;
          onChange(event.currentTarget.value.slice(0, Math.max(0, maxLength)));
        }}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            commit();
          }
        }}
      />
      {showCounter ? (
        <span className="tf-count" aria-hidden="true">
          {value.length}/{maxLength}
        </span>
      ) : null}
    </div>
  );
}
