import { afterEach, describe, expect, it, vi } from 'vitest';

import {
  prunePluginToastImages,
  readPluginToastImage,
  showPluginToast,
} from '@/plugins/pluginToast';
import { dismissToast, uiStore } from '@/store/ui';

afterEach(() => {
  vi.useRealTimers();
  prunePluginToastImages(new Set());
  for (const toast of [...uiStore.get().toasts]) {
    dismissToast(toast.id);
  }
});

describe('plugin toast bridge', () => {
  it('keeps a thumbnail for the toast it just pushed', () => {
    vi.useFakeTimers();
    showPluginToast('Hello from a plugin', 'success', 'data:image/png;base64,AA');

    const latest = uiStore.get().toasts.at(-1);
    expect(latest?.message).toBe('Hello from a plugin');
    expect(latest?.tone).toBe('success');
    expect(latest ? readPluginToastImage(latest.id) : undefined).toBe('data:image/png;base64,AA');
  });

  it('pushes plain toasts without a thumbnail', () => {
    vi.useFakeTimers();
    showPluginToast('Plain', 'info');

    const latest = uiStore.get().toasts.at(-1);
    expect(latest?.message).toBe('Plain');
    expect(latest ? readPluginToastImage(latest.id) : undefined).toBeUndefined();
  });

  it('prunes thumbnails once the toast is no longer active', () => {
    vi.useFakeTimers();
    showPluginToast('With image', 'info', 'data:image/png;base64,AA');
    const latest = uiStore.get().toasts.at(-1);
    if (!latest) {
      throw new Error('toast was not pushed');
    }

    prunePluginToastImages(new Set([latest.id]));
    expect(readPluginToastImage(latest.id)).toBe('data:image/png;base64,AA');

    prunePluginToastImages(new Set());
    expect(readPluginToastImage(latest.id)).toBeUndefined();
  });
});
