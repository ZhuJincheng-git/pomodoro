import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { TOMATO_PLUGIN_ID } from '@/lib/constants';
import { setInstalledPlugins } from '@/store/plugins';
import { setSettings, settingsStore } from '@/store/settings';
import type { AppSettings, PluginCode, PluginEntry } from '@/types/contract';
import { PluginsView } from '@/views/PluginsView';

const { updateSettings } = vi.hoisted(() => ({ updateSettings: vi.fn() }));

vi.mock('@/api/ipc', () => ({
  IpcError: class IpcError extends Error {},
  ipc: {
    updateSettings,
    pluginsList: vi.fn(() => Promise.resolve([])),
    openPluginsDir: vi.fn(() => Promise.resolve()),
  },
}));

const javascriptCode: PluginCode = {
  runtime: 'javascript',
  entry: 'main.js',
  interpreter: null,
  args: [],
  hooks: ['app.started'],
  heartbeat: null,
};

function makeSettings(patch: Partial<AppSettings> = {}): AppSettings {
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
    lastView: 'plugins',
    windowBounds: null,
    ...patch,
  };
}

function makePlugin(patch: Partial<PluginEntry> = {}): PluginEntry {
  return {
    id: 'example.script',
    name: 'Script',
    description: 'Runs code',
    version: '1.0.0',
    author: 'Example',
    kind: 'ambient',
    ambient: { noise: 'white', volume: 0 },
    dial: null,
    settings: [],
    code: javascriptCode,
    ...patch,
  };
}

beforeEach(() => {
  updateSettings.mockReset();
  updateSettings.mockImplementation((settings: AppSettings) => Promise.resolve(settings));
  setSettings(makeSettings());
  setInstalledPlugins([]);
});

describe('PluginsView trust flow', () => {
  it('asks for trust before enabling third-party code and marks the row with a CODE badge', async () => {
    const user = userEvent.setup();
    const plugin = makePlugin();
    setInstalledPlugins([plugin]);
    render(<PluginsView />);

    expect(screen.getByText('CODE')).toBeInTheDocument();
    expect(
      screen.getByTitle('This plugin executes code — make sure you trust its source.'),
    ).toBeInTheDocument();

    await user.click(screen.getByRole('switch', { name: plugin.name }));
    expect(screen.getByRole('dialog', { name: 'Enable executable plugin?' })).toBeInTheDocument();
    expect(screen.getByText('Script', { selector: '.trust-name' })).toBeInTheDocument();
    expect(screen.getByText('By Example')).toBeInTheDocument();
    expect(updateSettings).not.toHaveBeenCalled();

    await user.click(screen.getByRole('button', { name: 'Enable anyway' }));
    await waitFor(() => {
      expect(updateSettings).toHaveBeenCalledTimes(1);
    });
    const written = updateSettings.mock.calls[0]?.[0] as AppSettings;
    expect(written.trustedPlugins[plugin.id]).toBe(true);
    expect(written.plugins[plugin.id]).toBe(true);
    await waitFor(() => {
      expect(settingsStore.get().settings?.trustedPlugins[plugin.id]).toBe(true);
      expect(settingsStore.get().settings?.plugins[plugin.id]).toBe(true);
    });
  });

  it('keeps the plugin disabled when the warning is cancelled', async () => {
    const user = userEvent.setup();
    const plugin = makePlugin();
    setInstalledPlugins([plugin]);
    render(<PluginsView />);

    await user.click(screen.getByRole('switch', { name: plugin.name }));
    await user.click(screen.getByRole('button', { name: 'Cancel' }));

    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(updateSettings).not.toHaveBeenCalled();
    expect(settingsStore.get().settings?.plugins[plugin.id]).not.toBe(true);
  });

  it('enables declarative third-party plugins without a prompt', async () => {
    const user = userEvent.setup();
    const plugin = makePlugin({ id: 'example.plain', name: 'Plain', code: null });
    setInstalledPlugins([plugin]);
    render(<PluginsView />);

    expect(screen.queryByText('CODE')).not.toBeInTheDocument();
    await user.click(screen.getByRole('switch', { name: plugin.name }));

    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    await waitFor(() => {
      expect(updateSettings).toHaveBeenCalledTimes(1);
    });
    const written = updateSettings.mock.calls[0]?.[0] as AppSettings;
    expect(written.plugins[plugin.id]).toBe(true);
    expect(written.trustedPlugins).toEqual({});
  });

  it('enables the built-in interactive tomato without a trust prompt', async () => {
    const user = userEvent.setup();
    render(<PluginsView />);

    await user.click(screen.getByRole('switch', { name: 'Tomato' }));

    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    await waitFor(() => {
      expect(updateSettings).toHaveBeenCalledTimes(1);
    });
    const written = updateSettings.mock.calls[0]?.[0] as AppSettings;
    expect(written.plugins[TOMATO_PLUGIN_ID]).toBe(true);
    expect(written.trustedPlugins).toEqual({});
  });

  it('does not prompt again for an already trusted executable plugin', async () => {
    const user = userEvent.setup();
    const plugin = makePlugin();
    setSettings(makeSettings({ trustedPlugins: { [plugin.id]: true } }));
    setInstalledPlugins([plugin]);
    render(<PluginsView />);

    await user.click(screen.getByRole('switch', { name: plugin.name }));

    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    await waitFor(() => {
      expect(updateSettings).toHaveBeenCalledTimes(1);
    });
    const written = updateSettings.mock.calls[0]?.[0] as AppSettings;
    expect(written.plugins[plugin.id]).toBe(true);
    expect(written.trustedPlugins[plugin.id]).toBe(true);
  });
});
