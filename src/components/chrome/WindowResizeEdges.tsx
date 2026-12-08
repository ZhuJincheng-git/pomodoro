/** Invisible drag handles on every window edge/corner for native resizing. */
import { windowApi, type ResizeDirection } from '@/api/window';
import { useStore } from '@/hooks/useStore';
import { uiStore } from '@/store/ui';

interface EdgeHandle {
  direction: ResizeDirection;
  className: string;
}

const HANDLES: readonly EdgeHandle[] = [
  { direction: 'NorthWest', className: 'resize-corner resize-nw' },
  { direction: 'North', className: 'resize-edge resize-n' },
  { direction: 'NorthEast', className: 'resize-corner resize-ne' },
  { direction: 'West', className: 'resize-edge resize-w' },
  { direction: 'East', className: 'resize-edge resize-e' },
  { direction: 'SouthWest', className: 'resize-corner resize-sw' },
  { direction: 'South', className: 'resize-edge resize-s' },
  { direction: 'SouthEast', className: 'resize-corner resize-se' },
];

/**
 * A frameless window has no native borders, so the shell recreates them as
 * transparent handles along all eight edges. Pressing one starts the OS resize
 * loop (`startResizeDragging`), which gives native drag behaviour, DPI handling
 * and the standard resize cursor for that edge.
 */
export function WindowResizeEdges(): React.JSX.Element | null {
  const mini = useStore(uiStore, (state) => state.mini);
  const fullscreen = useStore(uiStore, (state) => state.fullscreen);

  if (mini || fullscreen) {
    return null;
  }

  return (
    <div className="resize-edges" aria-hidden="true">
      {HANDLES.map((handle) => (
        <div
          key={handle.className}
          className={handle.className}
          onPointerDown={(event) => {
            event.preventDefault();
            windowApi.startResizing(handle.direction);
          }}
        />
      ))}
    </div>
  );
}
