/**
 * Plugin catalogue: the built-in white noise plugin plus every manifest found in
 * the user's plugin folder (see `src-tauri/src/plugins.rs`).
 */
import type { IconName } from '@/components/ui/Icon';
import type { TFunction } from '@/i18n';
import {
  BUILTIN_TOMATO,
  BUILTIN_WHITE_NOISE,
  BUILTIN_WHITE_NOISE_AMBIENT,
  BUILTIN_WHITE_NOISE_SETTINGS,
} from '@/plugins/builtin';
import type { PluginDefinition } from '@/plugins/types';
import type { LanguageId } from '@/types/contract';
import type { PluginEntry, PluginSetting } from '@/types/contract';

const NOISE_LABEL_KEYS = {
  white: 'noise.white',
  pink: 'noise.pink',
  brown: 'noise.brown',
} as const;

const KIND_ICONS: Record<'ambient' | 'dial' | 'utility', IconName> = {
  ambient: 'waves',
  dial: 'palette',
  utility: 'grid',
};

/**
 * The built-in schema carries neutral English labels for the pure resolution
 * path; the visible labels come from the i18n dictionary.
 */
function translateBuiltinSettings(t: TFunction): PluginSetting[] {
  return BUILTIN_WHITE_NOISE_SETTINGS.map((setting) => {
    if (setting.type !== 'select') {
      return setting;
    }
    return {
      ...setting,
      options: setting.options.map((option) => ({
        ...option,
        label: t(NOISE_LABEL_KEYS[option.value as keyof typeof NOISE_LABEL_KEYS]),
      })),
    };
  });
}

/** Built-in plugin: white / pink / brown noise generated with Web Audio. */
export function builtinWhiteNoise(t: TFunction): PluginDefinition {
  return {
    id: BUILTIN_WHITE_NOISE.id,
    name: t('plugins.whiteNoise'),
    description: t('plugins.whiteNoiseHint'),
    version: BUILTIN_WHITE_NOISE.version,
    author: BUILTIN_WHITE_NOISE.author,
    kind: 'ambient',
    builtin: true,
    icon: 'waves',
    ambient: BUILTIN_WHITE_NOISE_AMBIENT,
    dial: null,
    settings: translateBuiltinSettings(t),
    settingLabels: {},
    code: null,
  };
}

/** Built-in plugin: replaces the timer dial with the interactive tomato face. */
export function builtinTomato(t: TFunction): PluginDefinition {
  return {
    id: BUILTIN_TOMATO.id,
    name: t('plugins.tomato'),
    description: t('plugins.tomatoHint'),
    version: BUILTIN_TOMATO.version,
    author: BUILTIN_TOMATO.author,
    kind: 'utility',
    builtin: true,
    icon: 'tomato',
    ambient: null,
    dial: null,
    settings: [],
    settingLabels: {},
    code: null,
  };
}

interface LocalizedPlugin {
  entry: PluginEntry;
  settingLabels: Record<string, string>;
}

/** Pick translated metadata for the active UI language, falling back to the manifest. */
function localizedEntry(entry: PluginEntry, language: LanguageId): LocalizedPlugin {
  const locale = entry.locales?.[language];
  if (!locale) {
    return { entry, settingLabels: {} };
  }
  const settingLabels: Record<string, string> = {};
  const settings = entry.settings.map((setting) => {
    const translation = locale.settings?.[setting.key];
    if (!translation) {
      return setting;
    }
    settingLabels[setting.key] = translation.label;
    const labels = translation.options;
    if (!labels) {
      return setting;
    }
    if (setting.type === 'select' || setting.type === 'dropdown') {
      return {
        ...setting,
        options: setting.options.map((option) => ({
          ...option,
          label: labels[option.value] ?? option.label,
        })),
      };
    }
    if (setting.type === 'image') {
      return {
        ...setting,
        options: setting.options.map((option) => ({
          ...option,
          label: labels[option.value] ?? option.label,
        })),
      };
    }
    return setting;
  });
  return {
    entry: {
      ...entry,
      name: locale.name,
      description: locale.description ?? entry.description,
      settings,
    },
    settingLabels,
  };
}

/** Merge built-in plugins with installed manifests, built-ins first. */
export function buildPluginCatalog(
  installed: PluginEntry[],
  t: TFunction,
  language: LanguageId = 'en',
): PluginDefinition[] {
  const installedDefinitions: PluginDefinition[] = installed.map((entry) => {
    const localized = localizedEntry(entry, language);
    return {
      ...localized.entry,
      builtin: false,
      icon: KIND_ICONS[entry.kind],
      // Older manifests (or a future Rust schema change) may omit `settings`.
      settings: localized.entry.settings ?? [],
      settingLabels: localized.settingLabels,
      // Declarative-only manifests never declare runnable code.
      code: localized.entry.code ?? null,
    };
  });

  return [builtinWhiteNoise(t), builtinTomato(t), ...installedDefinitions];
}
