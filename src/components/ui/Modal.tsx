import { useEffect, useRef, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

import { Icon } from '@/components/ui/Icon';
import { IconButton } from '@/components/ui/IconButton';
import { useI18n } from '@/i18n';

export interface ModalProps {
  title: string;
  onClose: () => void;
  children: ReactNode;
  /** Optional test hook / styling hook. */
  className?: string;
}

/**
 * Small accessible modal rendered through a portal.
 *
 * Flat by design: a dimmed backdrop, a bordered surface card and a single close
 * icon button. Escape and backdrop clicks both close it.
 */
export function Modal({
  title,
  onClose,
  children,
  className,
}: ModalProps): React.JSX.Element | null {
  const { t } = useI18n();
  const cardRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const previousFocus =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    cardRef.current?.focus();

    const handleKeyDown = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') {
        event.stopPropagation();
        onClose();
      }
    };
    document.addEventListener('keydown', handleKeyDown, true);
    return () => {
      document.removeEventListener('keydown', handleKeyDown, true);
      previousFocus?.focus();
    };
  }, [onClose]);

  // Keep the mask inside the visible card instead of covering the native
  // window's transparent resize gutter.
  const host = document.querySelector('.window') ?? document.body;

  return createPortal(
    <div
      className="modal-backdrop"
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        className={className ? `modal-card ${className}` : 'modal-card'}
        role="dialog"
        aria-modal="true"
        aria-label={title}
        ref={cardRef}
        tabIndex={-1}
      >
        <div className="modal-head">
          <h2 className="modal-title">{title}</h2>
          <IconButton label={t('common.close')} onClick={onClose}>
            <Icon name="close" />
          </IconButton>
        </div>
        {children}
      </div>
    </div>,
    host,
  );
}
