import type { ButtonHTMLAttributes, ReactNode } from 'react';

import { cn } from '@/lib/cn';

export interface IconButtonProps {
  label: string;
  children: ReactNode;
  onClick?: () => void;
  className?: string;
  active?: boolean;
  danger?: boolean;
  disabled?: boolean;
  title?: string;
  type?: ButtonHTMLAttributes<HTMLButtonElement>['type'];
}

/** Square, 34px icon button used by the title bar and small inline actions. */
export function IconButton({
  label,
  children,
  onClick,
  className,
  active = false,
  danger = false,
  disabled = false,
  title,
  type = 'button',
}: IconButtonProps): React.JSX.Element {
  return (
    <button
      type={type}
      className={cn('ibtn', active && 'is-active', danger && 'is-danger', className)}
      onClick={onClick}
      disabled={disabled}
      aria-label={label}
      aria-pressed={active || undefined}
      title={title ?? label}
    >
      {children}
    </button>
  );
}
