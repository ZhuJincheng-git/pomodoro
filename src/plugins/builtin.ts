/**
 * Built-in white noise plugin.
 *
 * It is described with the same declarative shape as third-party plugins, which
 * keeps the plugin view and the settings dialog generic. The volume setting uses
 * the same 0-100 range the shell shows for numeric plugin settings.
 */
import type { PluginAmbient, PluginSetting } from '@/types/contract';
import { TOMATO_PLUGIN_ID, WHITE_NOISE_PLUGIN_ID } from '@/lib/constants';

/** Fallback used when the plugin has no stored values yet. */
export const BUILTIN_WHITE_NOISE_AMBIENT: PluginAmbient = { noise: 'white', volume: 0.4 };

/**
 * Schema of the built-in plugin. The labels are placeholders for the pure
 * resolution path; the catalogue replaces them with translated strings.
 */
export const BUILTIN_WHITE_NOISE_SETTINGS: PluginSetting[] = [
  {
    key: 'noise',
    type: 'select',
    icon: 'waves',
    default: 'white',
    options: [
      { value: 'white', label: 'White', icon: 'waves' },
      { value: 'pink', label: 'Pink', icon: 'waves' },
      { value: 'brown', label: 'Brown', icon: 'waves' },
    ],
  },
  {
    key: 'volume',
    type: 'number',
    icon: 'volume',
    min: 0,
    max: 100,
    step: 5,
    default: 40,
  },
];

export const BUILTIN_WHITE_NOISE = {
  id: WHITE_NOISE_PLUGIN_ID,
  version: '1.0.0',
  author: 'Orbit',
} as const;

/** Metadata of the built-in interactive tomato face. */
export const BUILTIN_TOMATO = {
  id: TOMATO_PLUGIN_ID,
  version: '1.0.0',
  author: 'Orbit',
} as const;
