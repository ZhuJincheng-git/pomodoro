/** Maps manifest icon names onto the bundled icon set (unknown → fallback). */
import type { IconName } from '@/components/ui/Icon';

const KNOWN_ICONS: readonly IconName[] = [
  'timer',
  'sounds',
  'history',
  'settings',
  'play',
  'pause',
  'reset',
  'next',
  'prev',
  'minimize',
  'close',
  'pin',
  'collapse',
  'expand',
  'check',
  'clock',
  'rhythm',
  'bell',
  'volume',
  'volumeOff',
  'power',
  'tray',
  'palette',
  'globe',
  'download',
  'trash',
  'keyboard',
  'info',
  'bars',
  'waves',
  'minus',
  'plus',
  'speaker',
  'grid',
  'folder',
  'maximize',
  'compress',
  'star',
];

const KNOWN = new Set<string>(KNOWN_ICONS);

/** Resolve an icon supplied by a plugin manifest. */
export function pluginIcon(name: string | null | undefined): IconName {
  if (name && KNOWN.has(name)) {
    return name as IconName;
  }
  return 'settings';
}
