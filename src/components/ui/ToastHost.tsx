import { useEffect } from 'react';

import { useStore } from '@/hooks/useStore';
import { cn } from '@/lib/cn';
import { prunePluginToastImages, readPluginToastImage } from '@/plugins/pluginToast';
import { dismissToast, uiStore } from '@/store/ui';

/**
 * Bottom centred stack of transient messages.
 *
 * Toasts are plain text by default; plugin toasts may carry a small thumbnail
 * pushed through `src/plugins/pluginToast.ts` (the store shape stays untouched).
 */
export function ToastHost(): React.JSX.Element {
  const toasts = useStore(uiStore, (state) => state.toasts);

  // Drop thumbnails for toasts that are no longer rendered.
  useEffect(() => {
    prunePluginToastImages(new Set(toasts.map((toast) => toast.id)));
  }, [toasts]);

  return (
    <div className="toast-host" role="status" aria-live="polite">
      {toasts.map((toast) => {
        const image = readPluginToastImage(toast.id);
        return (
          <button
            key={toast.id}
            type="button"
            className={cn('toast', `is-${toast.tone}`)}
            onClick={() => {
              dismissToast(toast.id);
            }}
          >
            {image ? <img className="toast-image" src={image} alt="" draggable={false} /> : null}
            <span className="toast-text">{toast.message}</span>
          </button>
        );
      })}
    </div>
  );
}
