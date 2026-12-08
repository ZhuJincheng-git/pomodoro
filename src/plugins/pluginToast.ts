/**
 * Bridge between the executable plugin host and the shared toast stack.
 *
 * `uiStore` owns the toast shape and cannot grow plugin-specific fields, so a
 * plugin toast is pushed as usual and its optional thumbnail is kept here in a
 * module-level map keyed by the toast id. `ToastHost` reads the image back when
 * it renders the toast and prunes entries once the toast is gone.
 *
 * `pushToast` does not return the toast id, but it writes the store
 * synchronously, so the newest toast is always the one we just pushed.
 */
import { pushToast, uiStore, type ToastTone } from '@/store/ui';

const toastImages = new Map<number, string>();

/** Push a plugin-originated toast, optionally with a small image (data URL). */
export function showPluginToast(message: string, tone: ToastTone = 'info', image?: string): void {
  pushToast(message, tone);
  if (!image) {
    return;
  }
  const { toasts } = uiStore.get();
  const latest = toasts[toasts.length - 1];
  if (latest) {
    toastImages.set(latest.id, image);
  }
}

/** Thumbnail for a toast id, or `undefined` for ordinary toasts. */
export function readPluginToastImage(id: number): string | undefined {
  return toastImages.get(id);
}

/** Drop image entries whose toast has already been dismissed. */
export function prunePluginToastImages(activeIds: ReadonlySet<number>): void {
  for (const id of toastImages.keys()) {
    if (!activeIds.has(id)) {
      toastImages.delete(id);
    }
  }
}
