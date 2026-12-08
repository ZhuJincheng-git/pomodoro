import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { ShortcutsDialog } from '@/components/settings/ShortcutsDialog';
import { setSettings } from '@/store/settings';
import { closeShortcuts, openShortcuts } from '@/store/ui';
import type { AppSettings } from '@/types/contract';

const { updateSettings } = vi.hoisted(() => ({ updateSettings: vi.fn() }));

vi.mock('@/api/ipc', () => ({
  IpcError: class IpcError extends Error {},
  ipc: { updateSettings },
}));

function makeSettings(): AppSettings {
  return {
    theme: 'sunrise',
    language: 'en',
    totalMin: 60,
    rhythmId: 'std',
    customRhythm: { focusMin: 25, shortMin: 5, longMin: 15, every: 4 },
    autoStartBreaks: true,
    autoStartFocus: true,
    reminderMode: 'toast',
    sound: true,
    launchAtLogin: false,
    recordStats: true,
    plugins: {},
    pluginSettings: {},
    trustedPlugins: {},
    lastView: 'settings',
    windowBounds: null,
  };
}

function pressKey(code: string, key = code): void {
  window.dispatchEvent(
    new KeyboardEvent('keydown', { code, key, bubbles: true, cancelable: true }),
  );
}

beforeEach(() => {
  updateSettings.mockReset();
  updateSettings.mockImplementation((settings: AppSettings) => Promise.resolve(settings));
  setSettings(makeSettings());
  openShortcuts();
});

afterEach(() => {
  closeShortcuts();
});

describe('ShortcutsDialog', () => {
  it('opens the shortcut settings window and rebinds a key', async () => {
    const user = userEvent.setup();
    render(<ShortcutsDialog />);

    expect(screen.getByRole('dialog', { name: 'Keyboard shortcuts' })).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Start / pause: Space' }));
    pressKey('KeyQ', 'q');

    await waitFor(() => {
      expect(updateSettings).toHaveBeenCalledTimes(1);
    });
    const written = updateSettings.mock.calls[0]?.[0] as AppSettings;
    expect(written.shortcuts?.toggle).toBe('KeyQ');
    expect(screen.queryByText('Press a key…')).not.toBeInTheDocument();
  });

  it('keeps the dialog open and explains a conflicting binding', async () => {
    const user = userEvent.setup();
    render(<ShortcutsDialog />);

    await user.click(screen.getByRole('button', { name: 'Reset current segment: R' }));
    pressKey('Space');

    expect(await screen.findByRole('alert')).toHaveTextContent('Start / pause');
    expect(updateSettings).not.toHaveBeenCalled();
  });

  it('resets all bindings to their defaults', async () => {
    const user = userEvent.setup();
    setSettings({ ...makeSettings(), shortcuts: { toggle: 'KeyQ' } });
    render(<ShortcutsDialog />);

    await user.click(screen.getByRole('button', { name: 'Reset to defaults' }));

    await waitFor(() => {
      expect(updateSettings).toHaveBeenCalledTimes(1);
    });
    const written = updateSettings.mock.calls[0]?.[0] as AppSettings;
    expect(written.shortcuts).toMatchObject({
      toggle: 'Space',
      reset: 'KeyR',
      next: 'KeyN',
      viewTimer: 'Digit1',
    });
  });

  it('cancels capture with Escape without closing the dialog', async () => {
    const user = userEvent.setup();
    render(<ShortcutsDialog />);

    await user.click(screen.getByRole('button', { name: 'Start / pause: Space' }));
    pressKey('Escape', 'Escape');

    expect(screen.getByRole('dialog', { name: 'Keyboard shortcuts' })).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.queryByText('Press a key…')).not.toBeInTheDocument();
    });
    expect(updateSettings).not.toHaveBeenCalled();
  });
});
