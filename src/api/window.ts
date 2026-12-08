/**
 * Window presentation helpers.
 *
 * Everything here is about *how the window looks and moves*: dragging, resizing,
 * the mini/normal morph and geometry persistence. The timer never depends on it.
 */
import {
  currentMonitor,
  getCurrentWindow,
  LogicalPosition,
  LogicalSize,
  PhysicalSize,
} from '@tauri-apps/api/window';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';

/**
 * Mirrors the `ResizeDirection` literal union of the Tauri window API (the type
 * is declared but not exported by `@tauri-apps/api/window`).
 */
export type ResizeDirection =
  'East' | 'North' | 'NorthEast' | 'NorthWest' | 'South' | 'SouthEast' | 'SouthWest' | 'West';

/** Logical (DPI independent) window rectangle. */
export interface LogicalBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

const appWindow = () => getCurrentWindow();

// ---------------------------------------------------------------------------
// Basic window operations
// ---------------------------------------------------------------------------

export const windowApi = {
  show: async (): Promise<void> => {
    const win = appWindow();
    await win.show();
    await win.setFocus();
  },
  hide: async (): Promise<void> => {
    await appWindow().hide();
  },
  minimize: async (): Promise<void> => {
    await appWindow().minimize();
  },
  close: async (): Promise<void> => {
    await appWindow().close();
  },
  setAlwaysOnTop: async (value: boolean): Promise<void> => {
    await appWindow().setAlwaysOnTop(value);
  },
  setResizable: async (value: boolean): Promise<void> => {
    await appWindow().setResizable(value);
  },
  /** Enter or leave native fullscreen mode. */
  setFullscreen: async (value: boolean): Promise<void> => {
    await appWindow().setFullscreen(value);
  },
  isFullscreen: (): Promise<boolean> => appWindow().isFullscreen(),
  /**
   * Mini view is smaller than the configured minimum window size, so the shell
   * relaxes the constraint around the morph (`null` removes it).
   */
  setMinSize: async (size: { width: number; height: number } | null): Promise<void> => {
    await appWindow().setMinSize(size ? new LogicalSize(size.width, size.height) : null);
  },
  startDragging: (): void => {
    void appWindow().startDragging();
  },
  startResizing: (direction: ResizeDirection): void => {
    void appWindow().startResizeDragging(direction);
  },
  isMinimized: () => appWindow().isMinimized(),
  isVisible: () => appWindow().isVisible(),
};

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

export async function readLogicalBounds(): Promise<LogicalBounds> {
  const win = appWindow();
  const [scale, position, size] = await Promise.all([
    win.scaleFactor(),
    win.outerPosition(),
    win.outerSize(),
  ]);

  return {
    x: position.x / scale,
    y: position.y / scale,
    width: size.width / scale,
    height: size.height / scale,
  };
}

async function applyLogicalBounds(bounds: LogicalBounds): Promise<void> {
  const win = appWindow();
  await Promise.all([
    win.setSize(new LogicalSize(Math.round(bounds.width), Math.round(bounds.height))),
    win.setPosition(new LogicalPosition(Math.round(bounds.x), Math.round(bounds.y))),
  ]);
}

/**
 * Tween the native window between two logical rectangles.
 *
 * The OS cannot animate window geometry, so the morph is done on the JS side
 * with a handful of small `setSize`/`setPosition` calls. Window position is
 * interpolated as well so the window appears to shrink towards its own centre
 * instead of jumping to a corner.
 *
 * Returns a promise that resolves once the last frame has been applied.
 */
let morphToken = 0;

/**
 * Animate the window with the native 60 fps loop.
 *
 * The Rust command applies size and position on the main thread every frame and
 * resolves after the last frame, which avoids the IPC stepping that a JS-side
 * tween produces on Windows. Returns `false` when the command is unavailable so
 * the caller can fall back to the JS tween (for example in a browser test).
 */
async function nativeMorph(target: LogicalBounds, durationMs: number): Promise<boolean> {
  try {
    await invoke('morph_window', { target, duration: Math.round(durationMs) });
    return true;
  } catch (error) {
    console.warn('[window] native morph unavailable, falling back to the JS tween', error);
    return false;
  }
}

/** JS fallback used when the native morph command cannot run. */
function jsMorph(target: LogicalBounds, durationMs: number): Promise<void> {
  const token = ++morphToken;
  return new Promise((resolve) => {
    void (async () => {
      const from = await readLogicalBounds();
      if (token !== morphToken) {
        resolve();
        return;
      }

      const frameCount = Math.max(8, Math.round(durationMs / 20));
      const ease = (t: number): number => 1 - Math.pow(1 - t, 4); // easeOutQuart

      for (let frame = 1; frame <= frameCount; frame += 1) {
        if (token !== morphToken) {
          resolve();
          return;
        }
        const progress = ease(frame / frameCount);
        await applyLogicalBounds({
          x: from.x + (target.x - from.x) * progress,
          y: from.y + (target.y - from.y) * progress,
          width: from.width + (target.width - from.width) * progress,
          height: from.height + (target.height - from.height) * progress,
        });
      }
      resolve();
    })();
  });
}

export async function morphWindow(target: LogicalBounds, durationMs: number): Promise<void> {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  if (reduced || durationMs <= 0) {
    cancelNativeMorph();
    return applyLogicalBounds(target);
  }

  morphToken += 1;
  const applied = await nativeMorph(target, durationMs);
  if (!applied) {
    await jsMorph(target, durationMs);
  }
}

/** Cancel an in-flight {@link morphWindow} so a new animation can take over. */
export function cancelMorph(): void {
  morphToken += 1;
  cancelNativeMorph();
}

/** Best-effort cancellation of the Rust animation loop. */
function cancelNativeMorph(): void {
  void invoke('cancel_window_morph').catch(() => undefined);
}

/**
 * Logical bounds of the monitor the window currently sits on.
 * Used to morph into/out of fullscreen instead of letting the OS jump.
 */
export async function readMonitorLogicalBounds(): Promise<LogicalBounds | null> {
  const monitor = await currentMonitor();
  if (!monitor) {
    return null;
  }
  const scale = monitor.scaleFactor || 1;
  return {
    x: monitor.position.x / scale,
    y: monitor.position.y / scale,
    width: monitor.size.width / scale,
    height: monitor.size.height / scale,
  };
}

/** A target rectangle that keeps `anchor` centred while resizing. */
export function centredBounds(origin: LogicalBounds, width: number, height: number): LogicalBounds {
  return {
    x: origin.x + (origin.width - width) / 2,
    y: origin.y + (origin.height - height) / 2,
    width,
    height,
  };
}

/**
 * Keep the first paint inside the monitor work area.
 *
 * On small logical desktops (a 1080p laptop at 150 % scaling has a 1280 x 680
 * logical work area) the configured 888 x 708 window would otherwise be clamped
 * flush against the screen edges. Scale the window down proportionally — the
 * card keeps its aspect ratio — and centre it. Windows that already fit are left
 * untouched so a user-chosen size is never overridden unnecessarily.
 */
export async function fitWindowToMonitor(): Promise<void> {
  const win = appWindow();
  const [monitor, size] = await Promise.all([currentMonitor(), win.outerSize()]);
  if (!monitor) {
    return;
  }

  const { workArea } = monitor;
  if (size.width <= workArea.size.width && size.height <= workArea.size.height) {
    return;
  }

  const scale = monitor.scaleFactor || 1;
  const margin = Math.round(18 * scale);
  const availableWidth = Math.max(1, workArea.size.width - margin * 2);
  const availableHeight = Math.max(1, workArea.size.height - margin * 2);
  const ratio = Math.min(availableWidth / size.width, availableHeight / size.height);

  await win.setSize(
    new PhysicalSize(Math.round(size.width * ratio), Math.round(size.height * ratio)),
  );
  await win.center();
}

// ---------------------------------------------------------------------------
// Persistence helpers
// ---------------------------------------------------------------------------

export interface PhysicalBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export async function readPhysicalBounds(): Promise<PhysicalBounds> {
  const win = appWindow();
  const [position, size] = await Promise.all([win.outerPosition(), win.outerSize()]);
  return {
    x: Math.round(position.x),
    y: Math.round(position.y),
    width: Math.round(size.width),
    height: Math.round(size.height),
  };
}

// ---------------------------------------------------------------------------
// Geometry change subscriptions
// ---------------------------------------------------------------------------

export async function onWindowResized(handler: () => void): Promise<UnlistenFn> {
  return appWindow().onResized(() => {
    handler();
  });
}

export async function onWindowMoved(handler: () => void): Promise<UnlistenFn> {
  return appWindow().onMoved(() => {
    handler();
  });
}
