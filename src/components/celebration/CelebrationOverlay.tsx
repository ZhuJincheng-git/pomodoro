/**
 * Full-screen transparent celebration overlay.
 *
 * This component is mounted in a dedicated click-through Tauri window (see
 * `index.html?celebration=1`) so confetti can fly outside the main app window.
 * The main window sends the concrete preset through `orbit://celebration`;
 * Rust shows the overlay for 6.5 seconds and then hides it again.
 */
import '@/styles/celebration.css';

import { listen } from '@tauri-apps/api/event';
import confetti from 'canvas-confetti';
import { useEffect, useRef } from 'react';

import { CELEBRATION_FX } from '@/components/celebration/effects';
import { isCelebrationPreset, resolveCelebrationPreset } from '@/lib/celebrations';
import { EVENTS } from '@/types/contract';

function sizeCanvas(canvas: HTMLCanvasElement): void {
  canvas.width = Math.max(1, window.innerWidth);
  canvas.height = Math.max(1, window.innerHeight);
}

export function CelebrationOverlay(): React.JSX.Element {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) {
      return undefined;
    }
    const context = canvas.getContext('2d', { willReadFrequently: true });
    if (!context) {
      return undefined;
    }
    sizeCanvas(canvas);
    const fire = confetti.create(canvas, { resize: true, useWorker: false });
    const handleResize = (): void => {
      sizeCanvas(canvas);
    };
    window.addEventListener('resize', handleResize);

    let unlisten: (() => void) | undefined;
    let disposed = false;
    void listen<string>(EVENTS.celebration, (event) => {
      if (disposed || !isCelebrationPreset(event.payload)) {
        return;
      }
      sizeCanvas(canvas);
      fire.reset();
      const effect = CELEBRATION_FX[resolveCelebrationPreset(event.payload)];
      effect?.(fire);
    }).then((disposeListener) => {
      if (disposed) {
        disposeListener();
      } else {
        unlisten = disposeListener;
      }
    });

    return () => {
      disposed = true;
      window.removeEventListener('resize', handleResize);
      unlisten?.();
      fire.reset();
    };
  }, []);

  return <canvas ref={canvasRef} className="celebration-canvas" aria-hidden="true" />;
}
