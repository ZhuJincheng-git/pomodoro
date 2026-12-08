/**
 * Horizontal strip of rounded-square image tiles, used by plugin `image`
 * settings.
 *
 * Images are `data:` URLs prepared by Rust from files inside the plugin folder
 * (never remote URLs). Tiles are real buttons with `aria-pressed`, so keyboard
 * and screen-reader support comes for free; ArrowLeft/ArrowRight also move
 * focus between tiles. The selected tile gets a 2px ink ring and a subtle
 * scale. The strip scrolls horizontally and reuses the global scrollbar styles.
 */
import { useRef } from 'react';

import { cn } from '@/lib/cn';

export interface ImagePickerOption {
  value: string;
  /** Optional label shown as a tooltip only. */
  label?: string | null;
  /** `data:` URL of the image. */
  image: string;
}

export interface ImagePickerProps {
  value: string;
  options: ImagePickerOption[];
  onChange: (value: string) => void;
  ariaLabel: string;
  className?: string;
}

export function ImagePicker({
  value,
  options,
  onChange,
  ariaLabel,
  className,
}: ImagePickerProps): React.JSX.Element {
  const tileRefs = useRef<Array<HTMLButtonElement | null>>([]);

  const focusSibling = (index: number, step: number): void => {
    if (options.length === 0) {
      return;
    }
    const next = (index + step + options.length) % options.length;
    tileRefs.current[next]?.focus();
  };

  return (
    <div className={cn('ip', className)}>
      <div className="ip-strip" role="group" aria-label={ariaLabel}>
        {options.map((option, index) => {
          const selected = option.value === value;
          return (
            <button
              key={option.value}
              ref={(element) => {
                tileRefs.current[index] = element;
              }}
              type="button"
              className={cn('ip-tile', selected && 'is-on')}
              aria-pressed={selected}
              aria-label={option.label ?? option.value}
              title={option.label ?? undefined}
              onClick={() => {
                onChange(option.value);
              }}
              onKeyDown={(event) => {
                if (event.key === 'ArrowLeft') {
                  event.preventDefault();
                  focusSibling(index, -1);
                } else if (event.key === 'ArrowRight') {
                  event.preventDefault();
                  focusSibling(index, 1);
                }
              }}
            >
              <img className="ip-img" src={option.image} alt="" draggable={false} />
            </button>
          );
        })}
      </div>
    </div>
  );
}
