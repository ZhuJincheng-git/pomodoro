/**
 * The dial is solved against the measured content box, mirroring the reference
 * design: the dock and controls scale with the ring, so the calculation is
 * refined a few times before being applied.
 */
import { useEffect, type RefObject } from 'react';

import { clamp } from '@/lib/format';

export function solveDialSize(width: number, height: number): number {
  let ring = 260;
  for (let pass = 0; pass < 4; pass += 1) {
    const ctrl = clamp(ring * 0.19, 48, 64);
    const reset = ctrl * 0.64;
    const padBottom = clamp(height * 0.032, 18, 34);
    const dock = ctrl + 12 + reset + padBottom + 12;
    const availableHeight = height - 52 - 48 - 28 - dock - 24;
    const availableWidth = width - 2 * clamp(width * 0.02, 8, 24);
    ring = clamp(Math.min(availableHeight, availableWidth), 130, 420);
  }
  return Math.floor(ring);
}

export function useDialSize(wrapRef: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const wrap = wrapRef.current;
    if (!wrap) {
      return;
    }
    const windowEl = wrap.closest('.window');
    if (!(windowEl instanceof HTMLElement)) {
      return;
    }

    const apply = (): void => {
      if (windowEl.dataset.mini === 'true') {
        return;
      }
      const width = wrap.clientWidth || windowEl.clientWidth;
      const height = windowEl.clientHeight;
      if (width <= 0 || height <= 0) {
        return;
      }
      windowEl.style.setProperty('--ring', `${solveDialSize(width, height)}px`);
    };

    apply();
    const observer = new ResizeObserver(apply);
    observer.observe(windowEl);
    observer.observe(wrap);
    return () => {
      observer.disconnect();
    };
  }, [wrapRef]);
}
