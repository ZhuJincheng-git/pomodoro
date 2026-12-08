/** A plugin the shell can render and apply, built-in or installed. */
import type { IconName } from '@/components/ui/Icon';
import type {
  PluginAmbient,
  PluginCode,
  PluginDial,
  PluginKind,
  PluginSetting,
} from '@/types/contract';

export interface PluginDefinition {
  id: string;
  name: string;
  description: string | null;
  version: string;
  author: string | null;
  kind: PluginKind;
  builtin: boolean;
  icon: IconName;
  ambient: PluginAmbient | null;
  dial: PluginDial | null;
  /** Declarative settings rendered by the shared plugin settings dialog. */
  settings: PluginSetting[];
  /** Translated setting labels keyed by setting key. */
  settingLabels: Record<string, string>;
  /** Executable part of the manifest (`null` for declarative-only plugins). */
  code: PluginCode | null;
}
