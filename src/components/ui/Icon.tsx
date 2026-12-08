/** Inline SVG icon set. Stroke based, 24px grid, single currentColor. */
import type { ReactNode } from 'react';

export type IconName =
  | 'timer'
  | 'sounds'
  | 'history'
  | 'settings'
  | 'play'
  | 'pause'
  | 'reset'
  | 'next'
  | 'prev'
  | 'minimize'
  | 'close'
  | 'pin'
  | 'collapse'
  | 'expand'
  | 'check'
  | 'clock'
  | 'rhythm'
  | 'bell'
  | 'volume'
  | 'volumeOff'
  | 'power'
  | 'tray'
  | 'palette'
  | 'globe'
  | 'download'
  | 'trash'
  | 'keyboard'
  | 'info'
  | 'bars'
  | 'waves'
  | 'minus'
  | 'plus'
  | 'speaker'
  | 'grid'
  | 'folder'
  | 'maximize'
  | 'compress'
  | 'star'
  | 'tomato';

const FILLED = new Set<string>(['play', 'pause']);

const PATHS: Record<IconName, ReactNode> = {
  timer: (
    <>
      <circle cx="12" cy="12" r="8.4" />
      <path d="M12 7.4V12l3 1.8" />
    </>
  ),
  sounds: (
    <>
      <path d="M4.5 9.9h3L12 6.3v11.4l-4.5-3.6h-3z" />
      <path d="M15.2 9.9a3.2 3.2 0 0 1 0 4.2" />
      <path d="M17.8 7.6a6.6 6.6 0 0 1 0 8.8" />
    </>
  ),
  history: (
    <>
      <path d="M3.2 12a8.8 8.8 0 1 0 2.7-6.3" />
      <path d="M3.2 4.4v4.2h4.2" />
      <path d="M12 7.8V12l2.9 1.8" />
    </>
  ),
  settings: (
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.7 1.7 0 0 0 .34 1.87l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.7 1.7 0 0 0-1.87-.34 1.7 1.7 0 0 0-1.03 1.56V21a2 2 0 1 1-4 0v-.09A1.7 1.7 0 0 0 9 19.36a1.7 1.7 0 0 0-1.87.34l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.7 1.7 0 0 0 4.64 15a1.7 1.7 0 0 0-1.55-1H3a2 2 0 1 1 0-4h.09A1.7 1.7 0 0 0 4.64 9a1.7 1.7 0 0 0-.34-1.87l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.7 1.7 0 0 0 9 4.64h.08A1.7 1.7 0 0 0 10 3.09V3a2 2 0 1 1 4 0v.09a1.7 1.7 0 0 0 1.03 1.55 1.7 1.7 0 0 0 1.87-.34l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.7 1.7 0 0 0 19.36 9v.08a1.7 1.7 0 0 0 1.55 1H21a2 2 0 1 1 0 4h-.09a1.7 1.7 0 0 0-1.51 1z" />
    </>
  ),
  play: <path d="M9 6.2 18.2 12 9 17.8Z" />,
  pause: (
    <>
      <rect x="8" y="6" width="3.2" height="12" rx="1.6" />
      <rect x="12.8" y="6" width="3.2" height="12" rx="1.6" />
    </>
  ),
  reset: (
    <>
      <path d="M3.2 12a8.8 8.8 0 1 0 8.8-8.8 9.6 9.6 0 0 0-6.6 2.7L3.2 8.2" />
      <path d="M3.2 3.6v4.6h4.6" />
    </>
  ),
  next: (
    <>
      <path d="M5.5 6.6 13 12l-7.5 5.4z" />
      <path d="M17 6.4v11.2" />
    </>
  ),
  prev: (
    <>
      <path d="M18.5 6.6 11 12l7.5 5.4z" />
      <path d="M7 6.4v11.2" />
    </>
  ),
  minimize: <path d="M6 12h12" />,
  close: (
    <>
      <path d="M6.4 6.4 17.6 17.6" />
      <path d="M17.6 6.4 6.4 17.6" />
    </>
  ),
  pin: (
    <>
      <path d="M12 17v5" />
      <path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z" />
    </>
  ),
  collapse: (
    <>
      <rect x="3" y="4" width="18" height="16" rx="4.5" />
      <path d="M12 8.2v5" />
      <path d="M9.8 11.2 12 13.4l2.2-2.2" />
    </>
  ),
  expand: (
    <>
      <rect x="3" y="4" width="18" height="16" rx="4.5" />
      <path d="M12 13.4V8.2" />
      <path d="M9.8 10.4 12 8.2l2.2 2.2" />
    </>
  ),
  check: <path d="M5 12.8 9.6 17.4 19 7.4" />,
  clock: (
    <>
      <circle cx="12" cy="12" r="8.2" />
      <path d="M12 7.4V12l3 1.8" />
    </>
  ),
  rhythm: <path d="M4 12h3l2.4-5 3.6 10 2.2-5H20" />,
  bell: (
    <>
      <path d="M18 15.2V10a6 6 0 1 0-12 0v5.2L4.4 17.8h15.2z" />
      <path d="M10 20.4a2 2 0 0 0 4 0" />
    </>
  ),
  volume: (
    <>
      <path d="M11 5.4 6.6 9.2H4.2v5.6h2.4L11 18.6z" />
      <path d="M15 9.6a3.4 3.4 0 0 1 0 4.8" />
      <path d="M17.4 7.6a6.8 6.8 0 0 1 0 8.8" />
    </>
  ),
  volumeOff: (
    <>
      <path d="M11 5.4 6.6 9.2H4.2v5.6h2.4L11 18.6z" />
      <path d="M15.4 9.8 19.8 14.2" />
      <path d="M19.8 9.8 15.4 14.2" />
    </>
  ),
  power: (
    <>
      <path d="M12 4.2v7" />
      <path d="M16.8 7.6a6.4 6.4 0 1 1-9.6 0" />
    </>
  ),
  tray: (
    <>
      <path d="M4 14.2h4l1.4 2.2h5.2l1.4-2.2h4" />
      <path d="M6.2 5.4h11.6l2.2 8.8V19H4v-4.8z" />
    </>
  ),
  palette: (
    <>
      <circle cx="12" cy="12" r="8.2" />
      <path d="M12 3.8a8.2 8.2 0 0 1 0 16.4z" />
    </>
  ),
  globe: (
    <>
      <circle cx="12" cy="12" r="8.2" />
      <path d="M3.8 12h16.4" />
      <path d="M12 3.8a13 13 0 0 1 0 16.4 13 13 0 0 1 0-16.4z" />
    </>
  ),
  download: (
    <>
      <path d="M12 4v10" />
      <path d="M8.4 10.6 12 14.2l3.6-3.6" />
      <path d="M5 18.4h14" />
    </>
  ),
  trash: (
    <>
      <path d="M4.8 6.6h14.4" />
      <path d="M9.4 6.6V4.8h5.2v1.8" />
      <path d="M6.6 6.6 7.4 19.2h9.2l.8-12.6" />
    </>
  ),
  keyboard: (
    <>
      <rect x="3" y="6.4" width="18" height="11.2" rx="2.6" />
      <path d="M7 10h.01M10.4 10h.01M13.8 10h.01M17.2 10h.01M8 13.6h8" />
    </>
  ),
  info: (
    <>
      <circle cx="12" cy="12" r="8.2" />
      <path d="M12 11v5.2" />
      <path d="M12 8h.01" />
    </>
  ),
  bars: (
    <>
      <path d="M4.5 19.5h15" />
      <path d="M7.8 16.2V10" />
      <path d="M12 16.2V5.8" />
      <path d="M16.2 16.2v-3.8" />
    </>
  ),
  waves: (
    <>
      <path d="M3.4 9.2c1.4-1.6 2.8-1.6 4.2 0s2.8 1.6 4.2 0 2.8-1.6 4.2 0 2.8 1.6 4.2 0" />
      <path d="M3.4 15c1.4-1.6 2.8-1.6 4.2 0s2.8 1.6 4.2 0 2.8-1.6 4.2 0 2.8 1.6 4.2 0" />
    </>
  ),
  minus: <path d="M6 12h12" />,
  plus: (
    <>
      <path d="M12 6v12" />
      <path d="M6 12h12" />
    </>
  ),
  grid: (
    <>
      <rect x="3.5" y="3.5" width="7" height="7" rx="2" />
      <rect x="13.5" y="3.5" width="7" height="7" rx="2" />
      <rect x="3.5" y="13.5" width="7" height="7" rx="2" />
      <rect x="13.5" y="13.5" width="7" height="7" rx="2" />
    </>
  ),
  folder: (
    <>
      <path d="M3.5 7.2a2 2 0 0 1 2-2h3.2l2 2.2h7.8a2 2 0 0 1 2 2v8.4a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" />
    </>
  ),
  maximize: (
    <>
      <path d="M9 4.5H4.5V9" />
      <path d="M15 4.5h4.5V9" />
      <path d="M19.5 15v4.5H15" />
      <path d="M9 19.5H4.5V15" />
    </>
  ),
  star: <path d="M12 3.6l2.6 5.3 5.9.9-4.3 4.1 1 5.8-5.2-2.8-5.2 2.8 1-5.8-4.3-4.1 5.9-.9z" />,
  tomato: (
    <>
      <path d="M12 7.2c-4.2 0-7.2 2.9-7.2 7.1 0 3.2 2.7 5.4 7.2 5.4s7.2-2.2 7.2-5.4c0-4.2-3-7.1-7.2-7.1Z" />
      <path d="M12 7.2c-.1-1.4.5-2.6 1.8-3.2" />
      <path d="M12 7.3c-1.4-.3-2.8.2-3.7 1.2" />
      <path d="M12 7.3c1.2-.8 2.7-.9 4.1-.2" />
    </>
  ),
  compress: (
    <>
      <path d="M4.5 9H9V4.5" />
      <path d="M19.5 9H15V4.5" />
      <path d="M15 19.5V15h4.5" />
      <path d="M9 19.5V15H4.5" />
    </>
  ),
  speaker: (
    <>
      <path d="M10.6 5.6 6.3 9.3H4.1v5.4h2.2l4.3 3.7z" />
      <path d="M14.4 9.4a3.8 3.8 0 0 1 0 5.2" />
    </>
  ),
};

export interface IconProps {
  name: IconName;
  className?: string;
  strokeWidth?: number;
}

export function Icon({ name, className, strokeWidth = 1.75 }: IconProps): React.JSX.Element {
  const filled = FILLED.has(name);
  return (
    <svg
      viewBox="0 0 24 24"
      className={className}
      aria-hidden="true"
      fill={filled ? 'currentColor' : 'none'}
      stroke="currentColor"
      strokeWidth={filled ? 1.2 : strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {PATHS[name]}
    </svg>
  );
}

/** The Orbit mark: a dial with hands. Used by the title bar and the boot screen. */
export function OrbitMark({ className }: { className?: string }): React.JSX.Element {
  return (
    <svg viewBox="0 0 24 24" className={className} aria-hidden="true" fill="none">
      <circle cx="12" cy="12" r="8.6" stroke="currentColor" strokeWidth="1.9" />
      <path
        d="M12 7.2V12l3.4 2"
        stroke="currentColor"
        strokeWidth="1.9"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle cx="12" cy="12" r="1.35" fill="currentColor" />
    </svg>
  );
}
