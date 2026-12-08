/** Configurable global keyboard shortcuts and their persistence helpers. */
import type { IconName } from '@/components/ui/Icon';
import type { MessageKey } from '@/i18n';

export type ShortcutAction =
  | 'toggle'
  | 'reset'
  | 'next'
  | 'prev'
  | 'viewTimer'
  | 'viewPlugins'
  | 'viewHistory'
  | 'viewSettings'
  | 'mini';

export interface ShortcutDefinition {
  action: ShortcutAction;
  defaultCode: string;
  labelKey: MessageKey;
  icon: IconName;
}

/** One entry per configurable shortcut, in the order shown in the dialog. */
export const SHORTCUT_DEFINITIONS: readonly ShortcutDefinition[] = [
  { action: 'toggle', defaultCode: 'Space', labelKey: 'shortcuts.toggle', icon: 'play' },
  { action: 'reset', defaultCode: 'KeyR', labelKey: 'shortcuts.actionReset', icon: 'reset' },
  { action: 'next', defaultCode: 'KeyN', labelKey: 'shortcuts.actionNext', icon: 'next' },
  { action: 'prev', defaultCode: 'KeyP', labelKey: 'shortcuts.actionPrev', icon: 'prev' },
  { action: 'viewTimer', defaultCode: 'Digit1', labelKey: 'shortcuts.viewTimer', icon: 'timer' },
  { action: 'viewPlugins', defaultCode: 'Digit2', labelKey: 'shortcuts.viewPlugins', icon: 'grid' },
  {
    action: 'viewHistory',
    defaultCode: 'Digit3',
    labelKey: 'shortcuts.viewHistory',
    icon: 'history',
  },
  {
    action: 'viewSettings',
    defaultCode: 'Digit4',
    labelKey: 'shortcuts.viewSettings',
    icon: 'settings',
  },
  { action: 'mini', defaultCode: 'KeyM', labelKey: 'shortcuts.mini', icon: 'minimize' },
] as const;

export type ShortcutBindings = Record<ShortcutAction, string>;

export const DEFAULT_SHORTCUT_BINDINGS: ShortcutBindings = {
  toggle: 'Space',
  reset: 'KeyR',
  next: 'KeyN',
  prev: 'KeyP',
  viewTimer: 'Digit1',
  viewPlugins: 'Digit2',
  viewHistory: 'Digit3',
  viewSettings: 'Digit4',
  mini: 'KeyM',
};

const BINDABLE_CODE =
  /^(?:Space|Key[A-Z]|Digit[0-9]|F(?:[1-9]|1[0-2])|Arrow(?:Up|Down|Left|Right))$/;

/** Key codes the shortcut dialog accepts (no Escape, Tab, modifiers or text keys). */
export function isBindableShortcutCode(code: string): boolean {
  return BINDABLE_CODE.test(code);
}

/** Human-readable label for an `event.code` value. */
export function formatShortcutCode(code: string): string {
  if (code === 'Space') {
    return 'Space';
  }
  if (/^Key[A-Z]$/.test(code)) {
    return code.slice(3);
  }
  if (/^Digit[0-9]$/.test(code)) {
    return code.slice(5);
  }
  switch (code) {
    case 'ArrowUp':
      return '↑';
    case 'ArrowDown':
      return '↓';
    case 'ArrowLeft':
      return '←';
    case 'ArrowRight':
      return '→';
    default:
      return code;
  }
}

const FALLBACK_CODES = [
  ...Object.values(DEFAULT_SHORTCUT_BINDINGS),
  ...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('').map((letter) => `Key${letter}`),
  ...'0123456789'.split('').map((digit) => `Digit${digit}`),
];

/**
 * Merge stored bindings with the defaults, dropping invalid values and keeping
 * every action mapped to a unique key code.
 */
export function resolveShortcutBindings(
  stored: Record<string, string> | undefined,
): ShortcutBindings {
  const resolved = {} as ShortcutBindings;
  const used = new Set<string>();

  for (const definition of SHORTCUT_DEFINITIONS) {
    const candidate = stored?.[definition.action];
    if (
      typeof candidate === 'string' &&
      isBindableShortcutCode(candidate) &&
      !used.has(candidate)
    ) {
      resolved[definition.action] = candidate;
      used.add(candidate);
    }
  }

  for (const definition of SHORTCUT_DEFINITIONS) {
    if (resolved[definition.action]) {
      continue;
    }
    const preferred = DEFAULT_SHORTCUT_BINDINGS[definition.action];
    const code = !used.has(preferred)
      ? preferred
      : (FALLBACK_CODES.find((item) => !used.has(item)) ?? preferred);
    resolved[definition.action] = code;
    used.add(code);
  }

  return resolved;
}

/** Action currently bound to `code`, if any. */
export function shortcutActionForCode(
  bindings: ShortcutBindings,
  code: string,
): ShortcutAction | null {
  for (const definition of SHORTCUT_DEFINITIONS) {
    if (bindings[definition.action] === code) {
      return definition.action;
    }
  }
  return null;
}

/** A complete binding map with every action reset to its default. */
export function defaultShortcutBindings(): ShortcutBindings {
  return { ...DEFAULT_SHORTCUT_BINDINGS };
}
