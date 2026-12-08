import { describe, expect, it } from 'vitest';

import { buildPluginCatalog } from '@/plugins/catalog';
import { TOMATO_PLUGIN_ID, WHITE_NOISE_PLUGIN_ID } from '@/lib/constants';
import type { TFunction } from '@/i18n';
import type { PluginEntry } from '@/types/contract';

const t = ((key: string) => key) as TFunction;

const translatedPlugin: PluginEntry = {
  id: 'example.rain',
  name: 'Rain noise',
  description: 'Soft rain',
  version: '1.0.0',
  author: 'Example',
  kind: 'ambient',
  ambient: { noise: 'pink', volume: 0.4 },
  dial: null,
  settings: [],
  code: null,
  locales: {
    zh: { name: '雨声', description: '柔和的雨声' },
  },
};

const translatedSettingPlugin: PluginEntry = {
  ...translatedPlugin,
  id: 'example.rain-setting',
  settings: [
    {
      key: 'tone',
      type: 'select',
      icon: 'waves',
      default: 'soft',
      options: [
        { value: 'soft', label: 'Soft', icon: null },
        { value: 'hard', label: 'Hard', icon: null },
      ],
    },
  ],
  locales: {
    zh: {
      name: '雨声',
      description: '柔和的雨声',
      settings: {
        tone: { label: '音色', options: { soft: '柔和', hard: '强烈' } },
      },
    },
  },
};

describe('plugin catalogue built-ins', () => {
  it('lists the white noise plugin before the interactive tomato plugin', () => {
    const catalog = buildPluginCatalog([], t);
    expect(catalog.map((plugin) => plugin.id)).toEqual([WHITE_NOISE_PLUGIN_ID, TOMATO_PLUGIN_ID]);
    expect(catalog.every((plugin) => plugin.builtin)).toBe(true);
    expect(catalog[1]!).toMatchObject({
      icon: 'tomato',
      kind: 'utility',
      settings: [],
      code: null,
    });
  });

  it('uses a localized name and description when available', () => {
    const chinese = buildPluginCatalog([translatedPlugin], t, 'zh');
    expect(chinese[2]).toMatchObject({
      name: '雨声',
      description: '柔和的雨声',
    });

    const english = buildPluginCatalog([translatedPlugin], t, 'en');
    expect(english[2]).toMatchObject({
      name: 'Rain noise',
      description: 'Soft rain',
    });
  });

  it('localizes setting labels and option labels', () => {
    const catalog = buildPluginCatalog([translatedSettingPlugin], t, 'zh');
    const plugin = catalog[2]!;
    expect(plugin.settingLabels.tone).toBe('音色');
    expect(plugin.settings[0]).toMatchObject({
      type: 'select',
      options: [
        { value: 'soft', label: '柔和' },
        { value: 'hard', label: '强烈' },
      ],
    });
  });
});
