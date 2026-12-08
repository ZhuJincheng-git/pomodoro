/**
 * Imperative controller for the native window: mini/full morph, always-on-top
 * in mini view and geometry persistence.
 *
 * The React tree only renders state; all OS calls funnel through here so the
 * behaviour can be reasoned about in one place.
 */
import type { UnlistenFn } from '@tauri-apps/api/event';

import { ipc } from '@/api/ipc';
import {
  cancelMorph,
  centredBounds,
  morphWindow,
  onWindowMoved,
  onWindowResized,
  readLogicalBounds,
  readMonitorLogicalBounds,
  readPhysicalBounds,
  windowApi,
  type LogicalBounds,
} from '@/api/window';
import { MIN_WINDOW, MINI_WINDOW, NORMAL_WINDOW } from '@/lib/constants';
import { logEvent, logFailure } from '@/lib/log';
import { setFullscreen, setMini, uiStore } from '@/store/ui';
import type { UiCommandPayload } from '@/types/contract';

const MORPH_MS = 480;
const CONTENT_SWAP_IN_MS = 120;

let normalBounds: LogicalBounds | null = null;
let fullscreenRestoreBounds: LogicalBounds | null = null;
let transitioning = false;

const CARD_FADE_OUT_MS = 90;
const CARD_FADE_IN_MS = 170;
const CARD_REVEAL_SCALE = 0.985;

function wait(ms: number): Promise<void> {
  return new Promise((resolve) => window.setTimeout(resolve, ms));
}

/** The visible card; expansions fade it out while the native window is resized. */
function cardElement(): HTMLElement | null {
  const card = document.querySelector('.window');
  return card instanceof HTMLElement ? card : null;
}

function nextFrame(): Promise<void> {
  return new Promise((resolve) => {
    window.requestAnimationFrame(() => {
      window.requestAnimationFrame(() => {
        resolve();
      });
    });
  });
}

function resetCardStyles(card: HTMLElement | null): void {
  if (!card) {
    return;
  }
  card.style.removeProperty('transition');
  card.style.removeProperty('opacity');
  card.style.removeProperty('transform');
  card.style.removeProperty('transform-origin');
}

/**
 * Expansion path: fade the old card out, resize the native window in one step
 * while it is invisible, then reveal the target layout with a tiny zoom.
 *
 * Animating the native window frame by frame looks smooth at the window level,
 * but WebView2 repaints its surface a few frames later, so the card visibly lags
 * behind and the result is a left/right wobble. A single invisible resize plus a
 * crossfade is deterministic and immune to that lag.
 */
async function expandInvisible(afterResize: () => Promise<void>): Promise<void> {
  const card = cardElement();
  if (card) {
    card.style.transition = `opacity ${CARD_FADE_OUT_MS}ms ease`;
    card.style.opacity = '0';
    await wait(CARD_FADE_OUT_MS);
  }
  await afterResize();
  if (!card) {
    return;
  }
  // Prepare the reveal at the target size, then let it fade/zoom in.
  card.style.transition = 'none';
  card.style.opacity = '0';
  card.style.transformOrigin = 'center center';
  card.style.transform = `scale(${CARD_REVEAL_SCALE})`;
  void card.offsetWidth;
  card.style.transition = `opacity ${CARD_FADE_IN_MS}ms ease, transform 240ms var(--ease)`;
  card.style.opacity = '1';
  card.style.transform = 'scale(1)';
  await wait(240);
  resetCardStyles(card);
}

function saveNormalBounds(bounds: LogicalBounds): void {
  normalBounds = bounds;
  void readPhysicalBounds()
    .then((physical) => ipc.saveWindowBounds(physical))
    .catch((error: unknown) => {
      console.warn('[window] could not persist geometry', error);
    });
}

/** Shrink the window into the always-on-top mini view. */
export async function enterMini(): Promise<void> {
  if (uiStore.get().mini || transitioning) {
    return;
  }
  // Fullscreen geometry is not a sensible starting point for the mini view:
  // leave fullscreen first (its own transition), then morph down.
  if (uiStore.get().fullscreen) {
    await exitFullscreen();
    if (uiStore.get().fullscreen) {
      return;
    }
    await new Promise((resolve) => window.setTimeout(resolve, 120));
  }
  if (uiStore.get().mini || transitioning) {
    return;
  }
  transitioning = true;
  try {
    logEvent('[window] entering mini view');
    // These four operations are independent: running them in parallel removes
    // three IPC round-trips before the native morph starts.
    const [bounds] = await Promise.all([
      readLogicalBounds(),
      // The mini window is smaller than the configured minimum size.
      windowApi.setMinSize(null),
      // The mini view always stays above other windows.
      windowApi.setAlwaysOnTop(true),
      windowApi.setResizable(false),
    ]);
    saveNormalBounds(bounds);

    window.setTimeout(() => {
      setMini(true);
    }, CONTENT_SWAP_IN_MS);

    cancelMorph();
    await morphWindow(centredBounds(bounds, MINI_WINDOW.width, MINI_WINDOW.height), MORPH_MS);
    logEvent('[window] mini view active');
  } catch (error) {
    logFailure('[window] entering mini view failed', error);
    setMini(false);
    await windowApi.setResizable(true).catch(() => undefined);
    await windowApi
      .setMinSize({ width: MIN_WINDOW.width, height: MIN_WINDOW.height })
      .catch(() => undefined);
  } finally {
    transitioning = false;
  }
}

/** Restore the saved full-size geometry. */
export async function exitMini(): Promise<void> {
  if (!uiStore.get().mini || transitioning) {
    return;
  }
  transitioning = true;
  try {
    logEvent('[window] leaving mini view');
    const current = await readLogicalBounds();
    const target =
      normalBounds ?? centredBounds(current, NORMAL_WINDOW.width, NORMAL_WINDOW.height);

    await expandInvisible(async () => {
      setMini(false);
      await Promise.all([windowApi.setResizable(true), windowApi.setAlwaysOnTop(false)]);
      await nextFrame();
      cancelMorph();
      await morphWindow(target, 1);
      // Restore the normal minimum size once the window is back at full size.
      await windowApi
        .setMinSize({ width: MIN_WINDOW.width, height: MIN_WINDOW.height })
        .catch(() => undefined);
    });
  } catch (error) {
    logFailure('[window] leaving mini view failed', error);
    setMini(false);
    resetCardStyles(cardElement());
  } finally {
    transitioning = false;
  }
}

export async function toggleMini(): Promise<void> {
  if (uiStore.get().mini) {
    await exitMini();
  } else {
    await enterMini();
  }
}

/**
 * Enter fullscreen by morphing the window onto the monitor bounds first and
 * only then flipping the native fullscreen flag. The OS resize is instantaneous,
 * so doing it the other way round makes the window jump to the corner; the
 * morph makes the transition read as one continuous “zoom”.
 */
export async function enterFullscreen(): Promise<void> {
  if (uiStore.get().mini || uiStore.get().fullscreen || transitioning) {
    return;
  }
  transitioning = true;
  try {
    const current = await readLogicalBounds();
    const target = await readMonitorLogicalBounds();

    if (!target) {
      await windowApi.setFullscreen(true);
      setFullscreen(true);
      logEvent('[window] fullscreen enabled');
      return;
    }

    fullscreenRestoreBounds = current;
    await expandInvisible(async () => {
      setFullscreen(true);
      await nextFrame();
      cancelMorph();
      await morphWindow(target, 1);
      await windowApi.setFullscreen(true);
    });
    logEvent('[window] fullscreen enabled');
  } catch (error) {
    logFailure('[window] could not enter fullscreen', error);
    setFullscreen(false);
    await windowApi.setFullscreen(false).catch(() => undefined);
  } finally {
    transitioning = false;
  }
}

/** Morph back to the window bounds remembered before entering fullscreen. */
export async function exitFullscreen(): Promise<void> {
  if (!uiStore.get().fullscreen || transitioning) {
    return;
  }
  transitioning = true;
  try {
    setFullscreen(false);
    await windowApi.setFullscreen(false);
    const target = fullscreenRestoreBounds;
    fullscreenRestoreBounds = null;
    if (target) {
      cancelMorph();
      await morphWindow(target, 480);
    }
    logEvent('[window] fullscreen disabled');
  } catch (error) {
    logFailure('[window] could not leave fullscreen', error);
  } finally {
    transitioning = false;
  }
}

/** Toggle fullscreen (the title bar button and the Escape shortcut). */
export async function toggleFullscreen(): Promise<void> {
  if (uiStore.get().mini || transitioning) {
    return;
  }
  if (uiStore.get().fullscreen) {
    await exitFullscreen();
  } else {
    await enterFullscreen();
  }
}

/** Handle commands pushed from the Rust tray menu. */
export function handleUiCommand(payload: UiCommandPayload): void {
  switch (payload.command) {
    case 'toggle-mini':
      void toggleMini();
      break;
    case 'show-window':
      void windowApi.show().catch(() => undefined);
      break;
    default:
      break;
  }
}

/**
 * Persist the normal window geometry. Returns a disposer for React's effect
 * cleanup.
 */
export async function initWindowController(): Promise<() => void> {
  const unlisteners: UnlistenFn[] = [];
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  const scheduleBoundsSave = (): void => {
    if (uiStore.get().mini || uiStore.get().fullscreen || transitioning) {
      return;
    }
    if (saveTimer) {
      clearTimeout(saveTimer);
    }
    saveTimer = setTimeout(() => {
      saveTimer = null;
      void (async () => {
        try {
          // A minimized window has no meaningful geometry (Windows parks it at
          // -32000,-32000) and mini mode is temporary: never persist either.
          if (uiStore.get().mini || uiStore.get().fullscreen || transitioning) {
            return;
          }
          if (await windowApi.isMinimized()) {
            return;
          }
          const bounds = await readPhysicalBounds();
          if (
            bounds.width < 200 ||
            bounds.height < 200 ||
            bounds.x < -20_000 ||
            bounds.y < -20_000
          ) {
            return;
          }
          await ipc.saveWindowBounds(bounds);
        } catch (error) {
          logFailure('[window] could not save geometry', error);
        }
      })();
    }, 600);
  };

  unlisteners.push(await onWindowResized(scheduleBoundsSave));
  unlisteners.push(await onWindowMoved(scheduleBoundsSave));

  // Fullscreen is never persisted across launches, but keep the shell state in
  // sync in case the OS enters/leaves it on its own.
  void windowApi
    .isFullscreen()
    .then(setFullscreen)
    .catch(() => undefined);

  return () => {
    if (saveTimer) {
      clearTimeout(saveTimer);
    }
    unlisteners.forEach((unlisten) => {
      void Promise.resolve(unlisten());
    });
  };
}
