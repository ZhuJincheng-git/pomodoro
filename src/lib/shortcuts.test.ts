import { describe, expect, it } from 'vitest';

import {
  DEFAULT_SHORTCUT_BINDINGS,
  formatShortcutCode,
  isBindableShortcutCode,
  resolveShortcutBindings,
  shortcutActionForCode,
} from '@/lib/shortcuts';

describe('keyboard shortcut bindings', () => {
  it('uses the defaults when nothing is stored', () => {
    expect(resolveShortcutBindings(undefined)).toEqual(DEFAULT_SHORTCUT_BINDINGS);
    expect(resolveShortcutBindings({})).toEqual(DEFAULT_SHORTCUT_BINDINGS);
  });

  it('keeps valid stored overrides', () => {
    const bindings = resolveShortcutBindings({ toggle: 'KeyQ', next: 'ArrowDown' });
    expect(bindings.toggle).toBe('KeyQ');
    expect(bindings.next).toBe('ArrowDown');
    expect(bindings.reset).toBe('KeyR');
  });

  it('drops invalid or reserved codes back to the defaults', () => {
    const bindings = resolveShortcutBindings({
      toggle: 'Escape',
      reset: 'NotAKey',
      mini: 'KeyM',
    });
    expect(bindings.toggle).toBe('Space');
    expect(bindings.reset).toBe('KeyR');
    expect(bindings.mini).toBe('KeyM');
  });

  it('keeps duplicate bindings unique', () => {
    const bindings = resolveShortcutBindings({ reset: 'Space', next: 'KeyN' });
    expect(bindings.toggle).not.toBe(bindings.reset);
    expect(new Set(Object.values(bindings)).size).toBe(Object.values(bindings).length);
  });

  it('finds the action for a key code', () => {
    expect(shortcutActionForCode(DEFAULT_SHORTCUT_BINDINGS, 'KeyN')).toBe('next');
    expect(shortcutActionForCode(DEFAULT_SHORTCUT_BINDINGS, 'KeyZ')).toBeNull();
  });

  it('formats key codes for display', () => {
    expect(formatShortcutCode('Space')).toBe('Space');
    expect(formatShortcutCode('KeyR')).toBe('R');
    expect(formatShortcutCode('Digit2')).toBe('2');
    expect(formatShortcutCode('F5')).toBe('F5');
    expect(formatShortcutCode('ArrowLeft')).toBe('←');
  });

  it('only accepts safe single-key codes', () => {
    expect(isBindableShortcutCode('Space')).toBe(true);
    expect(isBindableShortcutCode('KeyA')).toBe(true);
    expect(isBindableShortcutCode('Digit9')).toBe(true);
    expect(isBindableShortcutCode('F12')).toBe(true);
    expect(isBindableShortcutCode('Escape')).toBe(false);
    expect(isBindableShortcutCode('Tab')).toBe(false);
    expect(isBindableShortcutCode('ControlLeft')).toBe(false);
    expect(isBindableShortcutCode('KeyAB')).toBe(false);
    expect(isBindableShortcutCode('F13')).toBe(false);
  });
});
