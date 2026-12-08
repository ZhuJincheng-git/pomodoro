import { describe, expect, it } from 'vitest';

import { pluginHostQualifies } from '@/plugins/host/qualify';
import type { AppSettings, PluginCode, PluginEntry } from '@/types/contract';

const javascriptCode: PluginCode = {
  runtime: 'javascript',
  entry: 'main.js',
  interpreter: null,
  args: [],
  hooks: ['app.started'],
  heartbeat: null,
};

function makeEntry(patch: Partial<PluginEntry> = {}): PluginEntry {
  return {
    id: 'com.example.script',
    name: 'Script',
    description: null,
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
    lastView: 'timer',
    windowBounds: null,
    ...patch,
  };
}

describe('pluginHostQualifies', () => {
  it('requires enabled, trusted and a javascript runtime', () => {
    const entry = makeEntry();
    expect(
      pluginHostQualifies(
        entry,
        makeSettings({ plugins: { [entry.id]: true }, trustedPlugins: { [entry.id]: true } }),
      ),
    ).toBe(true);
  });

  it('rejects disabled plugins', () => {
    const entry = makeEntry();
    expect(pluginHostQualifies(entry, makeSettings({ trustedPlugins: { [entry.id]: true } }))).toBe(
      false,
    );
  });

  it('rejects untrusted plugins', () => {
    const entry = makeEntry();
    expect(pluginHostQualifies(entry, makeSettings({ plugins: { [entry.id]: true } }))).toBe(false);
    expect(
      pluginHostQualifies(
        entry,
        makeSettings({
          plugins: { [entry.id]: true },
          trustedPlugins: { [entry.id]: false },
        }),
      ),
    ).toBe(false);
  });

  it('rejects declarative and process plugins', () => {
    const settings = makeSettings({
      plugins: { 'com.example.script': true },
      trustedPlugins: { 'com.example.script': true },
    });
    expect(pluginHostQualifies(makeEntry({ code: null }), settings)).toBe(false);
    expect(
      pluginHostQualifies(
        makeEntry({ code: { ...javascriptCode, runtime: 'executable' } }),
        settings,
      ),
    ).toBe(false);
  });
});
