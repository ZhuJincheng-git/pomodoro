import { describe, expect, it } from 'vitest';

import {
  ambientFromConfig,
  dialFromConfig,
  isHexColour,
  resolvePluginConfig,
  sanitiseSettingValue,
} from '@/plugins/config';
import type { PluginDial, PluginSetting } from '@/types/contract';

const select: PluginSetting = {
  key: 'noise',
  type: 'select',
  icon: 'waves',
  default: 'white',
  options: [
    { value: 'white', label: 'White', icon: 'waves' },
    { value: 'pink', label: 'Pink', icon: null },
  ],
};

const number: PluginSetting = {
  key: 'volume',
  type: 'number',
  icon: 'volume',
  min: 0,
  max: 100,
  step: 5,
  default: 40,
};

const toggle: PluginSetting = { key: 'enabled', type: 'toggle', icon: 'bell', default: true };

const color: PluginSetting = {
  key: 'progress',
  type: 'color',
  icon: 'palette',
  default: '#f05a47',
};

const dropdown: PluginSetting = {
  key: 'mode',
  type: 'dropdown',
  icon: 'grid',
  default: 'compact',
  options: [
    { value: 'compact', label: 'Compact', icon: 'grid' },
    { value: 'wide', label: 'Wide', icon: null },
  ],
};

const text: PluginSetting = {
  key: 'label',
  type: 'text',
  icon: 'keyboard',
  maxLength: 8,
  default: 'orbit',
};

const image: PluginSetting = {
  key: 'art',
  type: 'image',
  icon: 'palette',
  default: 'rain',
  options: [
    { value: 'rain', label: 'Rain', image: 'data:image/png;base64,AA' },
    { value: 'sun', label: null, image: 'data:image/png;base64,BB' },
  ],
};

const dial: PluginDial = {
  progress: '#00f5d4',
  break: '#ff4d6d',
  track: '#1b263b',
  ink: '#e0fbfc',
  background: '#0b132b',
};

describe('isHexColour', () => {
  it('accepts 3, 6 and 8 digit hex colours', () => {
    expect(isHexColour('#fff')).toBe(true);
    expect(isHexColour('#F05A47')).toBe(true);
    expect(isHexColour('#f05a4780')).toBe(true);
  });

  it('rejects malformed colours', () => {
    expect(isHexColour('f05a47')).toBe(false);
    expect(isHexColour('#12345')).toBe(false);
    expect(isHexColour(123)).toBe(false);
    expect(isHexColour('red')).toBe(false);
  });
});

describe('sanitiseSettingValue', () => {
  it('keeps valid select values and rejects unknown options', () => {
    expect(sanitiseSettingValue(select, 'pink')).toBe('pink');
    expect(sanitiseSettingValue(select, 'green')).toBe('white');
    expect(sanitiseSettingValue(select, undefined)).toBe('white');
  });

  it('clamps numbers into the schema range', () => {
    expect(sanitiseSettingValue(number, 55)).toBe(55);
    expect(sanitiseSettingValue(number, 1000)).toBe(100);
    expect(sanitiseSettingValue(number, -20)).toBe(0);
    expect(sanitiseSettingValue(number, Number.NaN)).toBe(40);
    expect(sanitiseSettingValue(number, '55')).toBe(40);
  });

  it('falls back for wrong toggle types', () => {
    expect(sanitiseSettingValue(toggle, false)).toBe(false);
    expect(sanitiseSettingValue(toggle, 'yes')).toBe(true);
  });

  it('validates colour values', () => {
    expect(sanitiseSettingValue(color, '#abc')).toBe('#abc');
    expect(sanitiseSettingValue(color, 'not-a-colour')).toBe('#f05a47');
  });

  it('validates dropdown values against the option list', () => {
    expect(sanitiseSettingValue(dropdown, 'wide')).toBe('wide');
    expect(sanitiseSettingValue(dropdown, 'huge')).toBe('compact');
    expect(sanitiseSettingValue(dropdown, 3)).toBe('compact');
  });

  it('truncates text values to the schema maxLength', () => {
    expect(sanitiseSettingValue(text, 'hello')).toBe('hello');
    expect(sanitiseSettingValue(text, 'hello world!')).toBe('hello wo');
    expect(sanitiseSettingValue(text, 42)).toBe('orbit');
  });

  it('validates image values against the option list', () => {
    expect(sanitiseSettingValue(image, 'sun')).toBe('sun');
    expect(sanitiseSettingValue(image, 'moon')).toBe('rain');
    expect(sanitiseSettingValue(image, undefined)).toBe('rain');
  });
});

describe('resolvePluginConfig', () => {
  it('fills defaults for missing values and ignores unknown keys', () => {
    const config = resolvePluginConfig([select, number], { volume: 70, mystery: true });
    expect(config).toEqual({ noise: 'white', volume: 70 });
  });

  it('sanitises stored values', () => {
    const config = resolvePluginConfig([select, number, toggle, color], {
      noise: 'pink',
      volume: 1000,
      enabled: false,
      progress: '#123456',
    });
    expect(config).toEqual({
      noise: 'pink',
      volume: 100,
      enabled: false,
      progress: '#123456',
    });
  });

  it('returns an empty object for plugins without settings', () => {
    expect(resolvePluginConfig([], { anything: 1 })).toEqual({});
  });

  it('handles all seven setting types at once', () => {
    const config = resolvePluginConfig([select, dropdown, number, toggle, text, color, image], {
      noise: 'pink',
      mode: 'wide',
      volume: 55,
      enabled: false,
      label: 'focus mode',
      progress: '#123456',
      art: 'sun',
    });
    expect(config).toEqual({
      noise: 'pink',
      mode: 'wide',
      volume: 55,
      enabled: false,
      label: 'focus mo',
      progress: '#123456',
      art: 'sun',
    });
  });
});

describe('ambientFromConfig', () => {
  it('converts the 0-100 volume to 0..1 and validates the noise kind', () => {
    expect(
      ambientFromConfig({ noise: 'white', volume: 0.4 }, { noise: 'pink', volume: 75 }),
    ).toEqual({ noise: 'pink', volume: 0.75 });
    expect(
      ambientFromConfig({ noise: 'white', volume: 0.4 }, { noise: 'loud', volume: 250 }),
    ).toEqual({ noise: 'white', volume: 1 });
  });

  it('falls back when no values are stored', () => {
    expect(ambientFromConfig({ noise: 'brown', volume: 0.2 }, {})).toEqual({
      noise: 'brown',
      volume: 0.2,
    });
  });
});

describe('dialFromConfig', () => {
  it('applies valid colour overrides and keeps the manifest fallback otherwise', () => {
    const palette = dialFromConfig(dial, { progress: '#ABCDEF', track: 'nope' });
    expect(palette).toEqual({
      progress: '#abcdef',
      break: dial.break,
      track: dial.track,
      ink: dial.ink,
      background: dial.background,
    });
  });
});
