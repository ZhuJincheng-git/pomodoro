/**
 * Mounts the executable plugin host. Rendered once by the app shell
 * (`App.tsx`); it owns worker lifecycle only and renders nothing.
 */
import { usePluginHost } from '@/plugins/host/usePluginHost';

export function PluginHost(): React.JSX.Element | null {
  usePluginHost();
  return null;
}
