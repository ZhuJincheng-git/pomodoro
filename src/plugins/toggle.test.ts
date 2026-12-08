import { describe, expect, it } from 'vitest';

import { WHITE_NOISE_PLUGIN_ID } from '@/lib/constants';
import { pluginTogglePatch } from '@/plugins/toggle';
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
  ambient: { noise: 'pink', volume: 0.3 },
  dial: null,
  settings: [],
  code: null,
};

const dialPlugin: PluginEntry = {
  id: 'com.example.dial',
  name: 'Dial',
  description: null,
  version: '1.0.0',
  author: 'Example',
  kind: 'dial',
  ambient: null,
  settings: [],
  dial: {
    progress: '#111111',
    break: '#222222',
    track: '#333333',
    ink: '#444444',
    background: '#555555',
  },
  code: null,
};

const otherDialPlugin: PluginEntry = { ...dialPlugin, id: 'com.example.dial2' };

const cameraPlugin: PluginEntry = {
  id: 'com.example.camera',
  name: 'Camera snapshot',
  description: null,
  version: '1.0.0',
  author: 'Example',
  kind: 'utility',
  ambient: null,
  dial: null,
  settings: [],
  code: {
    runtime: 'executable',
    entry: 'main.py',
    interpreter: 'python',
    args: ['-u'],
    hooks: ['heartbeat'],
    heartbeat: {
      mode: 'normal',
      intervalSec: 0,
      intervalSetting: null,
      meanSec: 60,
      stddevSec: 2.5,
      minSec: 55,
      maxSec: 65,
    },
  },
};

const secondCameraPlugin: PluginEntry = { ...cameraPlugin, id: 'com.example.camera2' };

describe('pluginTogglePatch', () => {
  it('enables the built-in white noise plugin', () => {
    const patch = pluginTogglePatch(makeSettings(), [], WHITE_NOISE_PLUGIN_ID, true);
    expect(patch.plugins).toEqual({ [WHITE_NOISE_PLUGIN_ID]: true });
  });

  it('disables the built-in plugin when another ambient plugin is enabled', () => {
    const settings = makeSettings({ plugins: { [WHITE_NOISE_PLUGIN_ID]: true } });
    const patch = pluginTogglePatch(settings, [rainPlugin], rainPlugin.id, true);
    expect(patch.plugins).toEqual({
      [WHITE_NOISE_PLUGIN_ID]: false,
      [rainPlugin.id]: true,
    });
  });

  it('keeps only one dial plugin enabled', () => {
    const settings = makeSettings({ plugins: { [dialPlugin.id]: true } });
    const patch = pluginTogglePatch(
      settings,
      [dialPlugin, otherDialPlugin],
      otherDialPlugin.id,
      true,
    );
    expect(patch.plugins).toEqual({
      [dialPlugin.id]: false,
      [otherDialPlugin.id]: true,
    });
  });

  it('lets utility plugins run side by side', () => {
    const settings = makeSettings({
      plugins: { [WHITE_NOISE_PLUGIN_ID]: true, [cameraPlugin.id]: true },
    });
    const patch = pluginTogglePatch(
      settings,
      [rainPlugin, dialPlugin, cameraPlugin, secondCameraPlugin],
      secondCameraPlugin.id,
      true,
    );
    expect(patch.plugins).toEqual({
      [WHITE_NOISE_PLUGIN_ID]: true,
      [cameraPlugin.id]: true,
      [secondCameraPlugin.id]: true,
    });
  });

  it('can disable a plugin without touching the others', () => {
    const settings = makeSettings({
      plugins: { [WHITE_NOISE_PLUGIN_ID]: true, [rainPlugin.id]: true },
    });
    const patch = pluginTogglePatch(settings, [rainPlugin], WHITE_NOISE_PLUGIN_ID, false);
    expect(patch.plugins).toEqual({
      [WHITE_NOISE_PLUGIN_ID]: false,
      [rainPlugin.id]: true,
    });
  });
});
