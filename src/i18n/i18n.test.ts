import { describe, expect, it } from 'vitest';

import { translate } from '@/i18n';
import { en } from '@/i18n/en';
import { zh } from '@/i18n/zh';
import { RHYTHM_LABEL_KEYS, THEME_LABEL_KEYS } from '@/lib/constants';

describe('dictionaries', () => {
  it('have exactly the same keys', () => {
    expect(Object.keys(en).sort()).toEqual(Object.keys(zh).sort());
  });

  it('have no empty strings', () => {
    for (const dictionary of [zh, en]) {
      for (const value of Object.values(dictionary)) {
        expect(value.trim().length).toBeGreaterThan(0);
      }
    }
  });

  it('reference existing rhythm and theme label keys', () => {
    for (const key of Object.values(RHYTHM_LABEL_KEYS)) {
      expect(zh).toHaveProperty(key);
      expect(en).toHaveProperty(key);
    }
    for (const key of Object.values(THEME_LABEL_KEYS)) {
      expect(zh).toHaveProperty(key);
      expect(en).toHaveProperty(key);
    }
  });
});

describe('translate', () => {
  it('returns the requested language', () => {
    expect(translate('zh', 'nav.timer')).toBe('番茄钟');
    expect(translate('en', 'nav.timer')).toBe('Timer');
  });

  it('interpolates named placeholders', () => {
    expect(translate('en', 'time.minutesAgo', { count: 25 })).toBe('25 min ago');
    expect(translate('zh', 'timer.remaining', { time: '25:00' })).toBe('剩余 25:00');
  });

  it('leaves unknown placeholders untouched', () => {
    expect(translate('en', 'time.minutesAgo')).toBe('{count} min ago');
  });
});
