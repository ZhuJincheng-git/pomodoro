import { describe, expect, it } from 'vitest';

import { WHITE_NOISE_PLUGIN_ID } from '@/lib/constants';
import { resolveAmbient, resolveDial } from '@/plugins/resolve';
import type { AppSettings, PluginEntry } from '@/types/contract';

function makeSettings(patch: Partial<AppSettings> = {}): AppSettings {
  return {
    theme: 'sunrise',
    language: 'zh',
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

const rainPlugin: PluginEntry = {
  id: 'com.example.rain',
  name: 'Rain',
  description: null,
  version: '1.0.0',
  author: 'Example',
  kind: 'ambient',
  ambient: { noise: 'brown', volume: 0.25 },
  settings: [
    {
      key: 'volume',
      type: 'number',
      icon: 'volume',
      min: 0,
      max: 100,
      step: 5,
      default: 25,
    },
    {
      key: 'noise',
      type: 'select',
      icon: 'waves',
      default: 'brown',
      options: [
        { value: 'white', label: 'White', icon: 'waves' },
        { value: 'pink', label: 'Pink', icon: null },
        { value: 'brown', label: 'Brown', icon: null },
      ],
    },
  ],
  dial: null,
  code: null,
};

const dialPlugin: PluginEntry = {
  id: 'com.example.dial',
  name: 'Neon dial',
  description: null,
  version: '1.0.0',
  author: 'Example',
  kind: 'dial',
  ambient: null,
  settings: [
    {
      key: 'progress',
      type: 'color',
      icon: 'palette',
      default: '#00ffcc',
    },
  ],
  dial: {
    progress: '#00ffcc',
    break: '#ff00cc',
    track: '#112233',
    ink: '#ffffff',
    background: '#000000',
  },
  code: null,
};

describe('resolveAmbient', () => {
  it('returns null when nothing is enabled', () => {
    expect(resolveAmbient(makeSettings(), [rainPlugin])).toBeNull();
  });

  it('uses the built-in white noise defaults', () => {
    const settings = makeSettings({ plugins: { [WHITE_NOISE_PLUGIN_ID]: true } });
    expect(resolveAmbient(settings, [])).toEqual({
      sourceId: WHITE_NOISE_PLUGIN_ID,
      noise: 'white',
      volume: 0.4,
    });
  });

  it('applies stored settings of the built-in plugin', () => {
    const settings = makeSettings({
      plugins: { [WHITE_NOISE_PLUGIN_ID]: true },
      pluginSettings: { [WHITE_NOISE_PLUGIN_ID]: { noise: 'pink', volume: 70 } },
    });
    expect(resolveAmbient(settings, [])).toEqual({
      sourceId: WHITE_NOISE_PLUGIN_ID,
      noise: 'pink',
      volume: 0.7,
    });
  });

  it('uses an enabled third-party ambient plugin', () => {
    const settings = makeSettings({ plugins: { [rainPlugin.id]: true } });
    expect(resolveAmbient(settings, [rainPlugin])).toEqual({
      sourceId: rainPlugin.id,
      noise: 'brown',
      volume: 0.25,
    });
  });

  it('applies stored settings of a third-party ambient plugin', () => {
    const settings = makeSettings({
      plugins: { [rainPlugin.id]: true },
      pluginSettings: { [rainPlugin.id]: { noise: 'pink', volume: 55 } },
    });
    expect(resolveAmbient(settings, [rainPlugin])).toEqual({
      sourceId: rainPlugin.id,
      noise: 'pink',
      volume: 0.55,
    });
  });

  it('prefers the built-in plugin when both are enabled', () => {
    const settings = makeSettings({
      plugins: { [WHITE_NOISE_PLUGIN_ID]: true, [rainPlugin.id]: true },
    });
    expect(resolveAmbient(settings, [rainPlugin])?.sourceId).toBe(WHITE_NOISE_PLUGIN_ID);
  });
});

describe('resolveDial', () => {
  it('returns null when no dial plugin is enabled', () => {
    expect(resolveDial(makeSettings(), [dialPlugin])).toBeNull();
  });

  it('returns the palette of the enabled dial plugin', () => {
    const settings = makeSettings({ plugins: { [dialPlugin.id]: true } });
    expect(resolveDial(settings, [dialPlugin])).toEqual({
      sourceId: dialPlugin.id,
      palette: dialPlugin.dial,
    });
  });

  it('applies stored colour overrides of the dial plugin', () => {
    const settings = makeSettings({
      plugins: { [dialPlugin.id]: true },
      pluginSettings: { [dialPlugin.id]: { progress: '#AABBCC' } },
    });
    expect(resolveDial(settings, [dialPlugin])?.palette.progress).toBe('#aabbcc');
  });

  it('ignores enabled plugins without a palette', () => {
    const broken: PluginEntry = { ...dialPlugin, dial: null };
    const settings = makeSettings({ plugins: { [broken.id]: true } });
    expect(resolveDial(settings, [broken])).toBeNull();
  });
});
