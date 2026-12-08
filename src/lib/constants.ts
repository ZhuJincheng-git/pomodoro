/** Shared UI constants. Keep in sync with `src-tauri/tauri.conf.json`. */
import type { Rhythm, RhythmId, ThemeId } from '@/types/contract';

/** Transparent margin around the card so the CSS drop shadow has room. */
export const GUTTER = 14;
export const MINI_GUTTER = 10;

/** Card sizes in logical pixels (the reference design is 860 x 680). */
export const NORMAL_CARD = { width: 860, height: 680 } as const;
export const MINI_CARD = { width: 220, height: 88 } as const;

/** Native window sizes = card + 2 * gutter. */
export const NORMAL_WINDOW = {
  width: NORMAL_CARD.width + GUTTER * 2,
  height: NORMAL_CARD.height + GUTTER * 2,
} as const;
export const MINI_WINDOW = {
  width: MINI_CARD.width + MINI_GUTTER * 2,
  height: MINI_CARD.height + MINI_GUTTER * 2,
} as const;

/** Native window minimum size = minimum card + 2 * gutter. */
export const MIN_WINDOW = { width: 340 + GUTTER * 2, height: 440 + GUTTER * 2 } as const;

// ---------------------------------------------------------------------------
// Session length — the presets of the reference design.
// ---------------------------------------------------------------------------

export const TOTAL_PRESETS = [30, 45, 60, 90, 120, 150] as const;

// ---------------------------------------------------------------------------
// Rhythms
// ---------------------------------------------------------------------------

export const RHYTHM_LABEL_KEYS = {
  std: 'rhythm.std',
  deep: 'rhythm.deep',
  light: 'rhythm.light',
  custom: 'rhythm.custom',
} as const satisfies Record<RhythmId, string>;

export const RHYTHM_PRESETS: Record<Exclude<RhythmId, 'custom'>, Rhythm> = {
  std: { focusMin: 25, shortMin: 5, longMin: 15, every: 4 },
  deep: { focusMin: 45, shortMin: 10, longMin: 20, every: 3 },
  light: { focusMin: 15, shortMin: 3, longMin: 10, every: 4 },
};

/** Rhythms offered in the settings view, matching the reference design. */
export const RHYTHM_ORDER: RhythmId[] = ['std', 'deep', 'light'];

// ---------------------------------------------------------------------------
// Appearance
// ---------------------------------------------------------------------------

export const THEME_ORDER: ThemeId[] = ['sunrise', 'graphite', 'midnight'];

export const THEME_LABEL_KEYS = {
  sunrise: 'theme.sunrise',
  graphite: 'theme.graphite',
  midnight: 'theme.midnight',
} as const satisfies Record<ThemeId, string>;

// ---------------------------------------------------------------------------
// Plugins
// ---------------------------------------------------------------------------

/** Id of the built-in white noise plugin. */
export const WHITE_NOISE_PLUGIN_ID = 'orbit.white-noise';

/** Id of the built-in interactive tomato face plugin. */
export const TOMATO_PLUGIN_ID = 'orbit.tomato';

/** Built-in white noise plugin config (the plugin ships these fixed values). */
export const BUILTIN_WHITE_NOISE = { noise: 'white', volume: 0.4 } as const;
