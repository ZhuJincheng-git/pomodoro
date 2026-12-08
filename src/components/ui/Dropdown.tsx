/**
 * Accessible dropdown control shared by plugin `dropdown` settings and the app
 * settings pages.
 *
 * The pill trigger opens a portal popover positioned under it (flipping above
 * when there is no room). The popover closes on outside pointerdown, Escape or
 * selection and animates with a 150 ms scale+fade; the global reduced-motion
 * rule in `base.css` neutralises the animation. Keyboard support: Enter/Space
 * opens, Arrow keys move the active option, Home/End jump, Enter selects and
 * Escape closes. Styles use design tokens only.
 */
import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import { Icon, type IconName } from '@/components/ui/Icon';
import { cn } from '@/lib/cn';

export interface DropdownOption {
  value: string;
  label: string;
  icon?: IconName;
  /** Optional explanation shown in a tooltip while the option is hovered. */
  description?: string;
}

export interface DropdownProps {
  value: string;
  options: DropdownOption[];
  onChange: (value: string) => void;
  ariaLabel: string;
  className?: string;
}

const CLOSE_ANIMATION_MS = 120;
const MENU_GAP = 6;
const MENU_PADDING = 5;
const OPTION_HEIGHT = 30;
const MENU_MAX_HEIGHT = 264;

interface MenuPosition {
  top: number;
  left: number;
  width: number;
}

interface OptionTooltip {
  text: string;
  top: number;
  left: number;
}

const TOOLTIP_WIDTH = 220;
const TOOLTIP_GAP = 8;

export function Dropdown({
  value,
  options,
  onChange,
  ariaLabel,
  className,
}: DropdownProps): React.JSX.Element {
  const [open, setOpen] = useState(false);
  /** True while the popover plays its exit animation before unmounting. */
  const [closing, setClosing] = useState(false);
  const [activeIndex, setActiveIndex] = useState(0);
  const [position, setPosition] = useState<MenuPosition | null>(null);
  const [tooltip, setTooltip] = useState<OptionTooltip | null>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const closeTimerRef = useRef<number | null>(null);
  const listId = useId();

  const selectedIndex = options.findIndex((option) => option.value === value);
  const selected = selectedIndex >= 0 ? options[selectedIndex] : options[0];

  const measureMenu = useCallback((): MenuPosition | null => {
    const trigger = triggerRef.current;
    if (!trigger) {
      return null;
    }
    const rect = trigger.getBoundingClientRect();
    const root = document.querySelector<HTMLElement>('.window');
    const rootRect = root?.getBoundingClientRect();
    const viewportLeft = rootRect?.left ?? 0;
    const viewportTop = rootRect?.top ?? 0;
    const viewportWidth = rootRect?.width ?? window.innerWidth;
    const viewportHeight = rootRect?.height ?? window.innerHeight;
    const width = Math.max(rect.width, 160);
    const menuHeight = Math.min(options.length * OPTION_HEIGHT + MENU_PADDING * 2, MENU_MAX_HEIGHT);
    const triggerLeft = rect.left - viewportLeft;
    const triggerTop = rect.top - viewportTop;
    const left = Math.min(
      Math.max(MENU_GAP, triggerLeft),
      Math.max(MENU_GAP, viewportWidth - width - MENU_GAP),
    );
    const below = triggerTop + rect.height + MENU_GAP;
    const top =
      below + menuHeight > viewportHeight - MENU_GAP
        ? Math.max(MENU_GAP, triggerTop - menuHeight - MENU_GAP)
        : below;
    return { top, left, width };
  }, [options.length]);

  const clearCloseTimer = useCallback((): void => {
    if (closeTimerRef.current !== null) {
      window.clearTimeout(closeTimerRef.current);
      closeTimerRef.current = null;
    }
  }, []);

  const close = useCallback(
    (restoreFocus: boolean) => {
      if (!open || closing) {
        if (restoreFocus) {
          triggerRef.current?.focus();
        }
        return;
      }
      setTooltip(null);
      if (restoreFocus) {
        triggerRef.current?.focus();
      }
      // Reduced motion: skip the exit animation entirely.
      if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
        setOpen(false);
        return;
      }
      setClosing(true);
      clearCloseTimer();
      closeTimerRef.current = window.setTimeout(() => {
        closeTimerRef.current = null;
        setClosing(false);
        setOpen(false);
      }, CLOSE_ANIMATION_MS);
    },
    [clearCloseTimer, closing, open],
  );

  const openMenu = useCallback(() => {
    if (options.length === 0) {
      return;
    }
    clearCloseTimer();
    setTooltip(null);
    setClosing(false);
    setActiveIndex(selectedIndex >= 0 ? selectedIndex : 0);
    setPosition(measureMenu());
    setOpen(true);
  }, [clearCloseTimer, measureMenu, options.length, selectedIndex]);

  const select = useCallback(
    (index: number) => {
      const option = options[index];
      if (!option) {
        return;
      }
      onChange(option.value);
      close(true);
    },
    [close, onChange, options],
  );

  useEffect(
    () => () => {
      clearCloseTimer();
    },
    [clearCloseTimer],
  );

  // Track the trigger while the popover is open (window resize, list scroll).
  useLayoutEffect(() => {
    if (!open) {
      return undefined;
    }
    menuRef.current?.focus();
    const handleReflow = (): void => {
      const next = measureMenu();
      if (next) {
        setPosition(next);
      }
    };
    window.addEventListener('resize', handleReflow);
    window.addEventListener('scroll', handleReflow, true);
    return () => {
      window.removeEventListener('resize', handleReflow);
      window.removeEventListener('scroll', handleReflow, true);
    };
  }, [measureMenu, open]);

  useEffect(() => {
    if (!open) {
      return undefined;
    }

    // Capture at the window so Escape closes the menu before the Modal's
    // document-level capture handler would close the whole settings dialog.
    const handleKeyDown = (event: KeyboardEvent): void => {
      if (event.key !== 'Escape') {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      close(true);
    };
    const handlePointerDown = (event: PointerEvent): void => {
      const target = event.target;
      if (!(target instanceof Node)) {
        return;
      }
      if (menuRef.current?.contains(target) || triggerRef.current?.contains(target)) {
        return;
      }
      close(false);
    };

    window.addEventListener('keydown', handleKeyDown, true);
    document.addEventListener('pointerdown', handlePointerDown, true);
    return () => {
      window.removeEventListener('keydown', handleKeyDown, true);
      document.removeEventListener('pointerdown', handlePointerDown, true);
    };
  }, [close, open]);

  const showTooltip = (description: string, optionElement: HTMLDivElement): void => {
    const menu = menuRef.current;
    if (!menu) {
      return;
    }
    const optionRect = optionElement.getBoundingClientRect();
    const menuRect = menu.getBoundingClientRect();
    const viewportRight = window.innerWidth - MENU_GAP;
    const fitsRight = menuRect.right + TOOLTIP_GAP + TOOLTIP_WIDTH <= viewportRight;
    const left = fitsRight
      ? menuRect.right + TOOLTIP_GAP
      : Math.max(MENU_GAP, menuRect.left - TOOLTIP_GAP - TOOLTIP_WIDTH);
    const top = Math.max(MENU_GAP, Math.min(optionRect.top - 8, window.innerHeight - 96));
    setTooltip({ text: description, top, left });
  };

  const handleMenuKeyDown = (event: React.KeyboardEvent<HTMLDivElement>): void => {
    const lastIndex = options.length - 1;
    if (lastIndex < 0) {
      return;
    }
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        setActiveIndex((index) => (index >= lastIndex ? 0 : index + 1));
        break;
      case 'ArrowUp':
        event.preventDefault();
        setActiveIndex((index) => (index <= 0 ? lastIndex : index - 1));
        break;
      case 'Home':
        event.preventDefault();
        setActiveIndex(0);
        break;
      case 'End':
        event.preventDefault();
        setActiveIndex(lastIndex);
        break;
      case 'Enter':
      case ' ':
        event.preventDefault();
        select(activeIndex);
        break;
      case 'Tab':
        close(false);
        break;
      default:
        break;
    }
  };

  const handleTriggerKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>): void => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (!open) {
        openMenu();
      }
    }
  };

  const activeOption = options[activeIndex];
  const portalHost = document.querySelector<HTMLElement>('.window') ?? document.body;

  return (
    <>
      <button
        ref={triggerRef}
        type="button"
        className={cn('dd-trigger', className)}
        aria-label={ariaLabel}
        aria-haspopup="listbox"
        aria-expanded={open && !closing}
        aria-controls={open && !closing ? listId : undefined}
        onClick={() => {
          if (open && !closing) {
            close(true);
          } else {
            openMenu();
          }
        }}
        onKeyDown={handleTriggerKeyDown}
      >
        {selected?.icon ? <Icon name={selected.icon} className="dd-icon" /> : null}
        <span className="dd-label">{selected?.label ?? ariaLabel}</span>
        <span className="dd-chevron" aria-hidden="true" />
      </button>

      {open && position
        ? createPortal(
            <div
              ref={menuRef}
              id={listId}
              role="listbox"
              aria-label={ariaLabel}
              aria-activedescendant={activeOption ? `${listId}-option-${activeIndex}` : undefined}
              tabIndex={-1}
              className={cn('dd-pop', closing && 'is-closing')}
              aria-hidden={closing || undefined}
              style={{ top: position.top, left: position.left, width: position.width }}
              onKeyDown={handleMenuKeyDown}
              onMouseLeave={() => {
                setTooltip(null);
              }}
              onScroll={() => {
                setTooltip(null);
              }}
            >
              {options.map((option, index) => {
                const isSelected = option.value === value;
                return (
                  <div
                    key={option.value}
                    id={`${listId}-option-${index}`}
                    role="option"
                    aria-selected={isSelected}
                    className={cn(
                      'dd-option',
                      index === activeIndex && 'is-active',
                      isSelected && 'is-selected',
                    )}
                    onMouseEnter={(event) => {
                      setActiveIndex(index);
                      if (option.description) {
                        showTooltip(option.description, event.currentTarget);
                      } else {
                        setTooltip(null);
                      }
                    }}
                    onClick={() => {
                      select(index);
                    }}
                  >
                    {option.icon ? <Icon name={option.icon} className="dd-option-icon" /> : null}
                    <span className="dd-option-label">{option.label}</span>
                  </div>
                );
              })}
            </div>,
            portalHost,
          )
        : null}

      {tooltip
        ? createPortal(
            <div
              role="tooltip"
              className="dd-tooltip"
              style={{ top: tooltip.top, left: tooltip.left, width: TOOLTIP_WIDTH }}
            >
              {tooltip.text}
            </div>,
            document.body,
          )
        : null}
    </>
  );
}
