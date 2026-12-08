import { render } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import { PluginHost } from '@/components/plugins/PluginHost';

// The plugin host subscribes to Tauri events; in a DOM test the bridge is
// mocked so the component can mount without a WebView.
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => undefined)),
}));

describe('PluginHost', () => {
  it('renders nothing and stays inert until plugins are enabled', () => {
    const { container } = render(<PluginHost />);
    expect(container).toBeEmptyDOMElement();
  });
});
