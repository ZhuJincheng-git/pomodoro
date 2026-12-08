import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { PluginSettingControl } from '@/components/plugins/PluginSettingControl';
import { TrustPluginDialog } from '@/components/plugins/TrustPluginDialog';
import { Dropdown } from '@/components/ui/Dropdown';
import { ImagePicker } from '@/components/ui/ImagePicker';
import { TextField } from '@/components/ui/TextField';
import type { PluginSetting } from '@/types/contract';
const MODES = [
  { value: 'compact', label: 'Compact' },
  { value: 'wide', label: 'Wide' },
];
describe('Dropdown', () => {
  it('shows the selected label on the trigger', () => {
    render(
      <Dropdown ariaLabel="Mode" value="compact" options={MODES} onChange={() => undefined} />,
    );
    expect(screen.getByRole('button', { name: 'Mode' })).toHaveTextContent('Compact');
  });
  it('opens, moves the active option with arrows and selects with Enter', async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(<Dropdown ariaLabel="Mode" value="compact" options={MODES} onChange={onChange} />);
    await user.click(screen.getByRole('button', { name: 'Mode' }));
    expect(screen.getByRole('listbox', { name: 'Mode' })).toBeInTheDocument();
    await user.keyboard('{ArrowDown}');
    await user.keyboard('{Enter}');
    expect(onChange).toHaveBeenCalledWith('wide');
    expect(screen.queryByRole('listbox')).not.toBeInTheDocument();
  });
  it('keeps the menu mounted for the exit animation', async () => {
    const user = userEvent.setup();
    render(
      <Dropdown ariaLabel="Mode" value="compact" options={MODES} onChange={() => undefined} />,
    );
    await user.click(screen.getByRole('button', { name: 'Mode' }));
    await user.click(screen.getByRole('option', { name: 'Wide' }));
    const menu = document.querySelector('.dd-pop');
    expect(menu).not.toBeNull();
    expect(menu).toHaveClass('is-closing');
    await waitFor(() => {
      expect(document.querySelector('.dd-pop')).toBeNull();
    });
  });
  it('shows an optional option description as a hover tooltip', async () => {
    const user = userEvent.setup();
    const options = [
      { value: 'compact', label: 'Compact', description: 'Compact explanation' },
      { value: 'wide', label: 'Wide' },
    ];
    render(
      <Dropdown ariaLabel="Mode" value="compact" options={options} onChange={() => undefined} />,
    );
    await user.click(screen.getByRole('button', { name: 'Mode' }));
    await user.hover(screen.getByRole('option', { name: 'Compact' }));
    expect(screen.getByRole('tooltip')).toHaveTextContent('Compact explanation');

    await user.hover(screen.getByRole('option', { name: 'Wide' }));
    expect(screen.queryByRole('tooltip')).not.toBeInTheDocument();
  });

  it('selects an option with the pointer and closes on Escape', async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(<Dropdown ariaLabel="Mode" value="compact" options={MODES} onChange={onChange} />);
    await user.click(screen.getByRole('button', { name: 'Mode' }));
    await user.click(screen.getByRole('option', { name: 'Wide' }));
    expect(onChange).toHaveBeenCalledWith('wide');
    await user.click(screen.getByRole('button', { name: 'Mode' }));
    await user.keyboard('{Escape}');
    expect(screen.queryByRole('listbox')).not.toBeInTheDocument();
  });
});
describe('TextField', () => {
  function ControlledTextField({
    onChange,
    onCommit,
  }: {
    onChange: (value: string) => void;
    onCommit: (value: string) => void;
  }): React.JSX.Element {
    const [value, setValue] = useState('');
    return (
      <TextField
        ariaLabel="Quote"
        value={value}
        maxLength={5}
        onChange={(next) => {
          setValue(next);
          onChange(next);
        }}
        onCommit={onCommit}
      />
    );
  }
  it('truncates at maxLength and commits on Enter', async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    const onCommit = vi.fn();
    render(<ControlledTextField onChange={onChange} onCommit={onCommit} />);
    const input = screen.getByRole('textbox', { name: 'Quote' });
    await user.type(input, 'abcdefg');
    expect(input).toHaveValue('abcde');
    expect(onChange).toHaveBeenLastCalledWith('abcde');
    await user.keyboard('{Enter}');
    expect(onCommit).toHaveBeenCalledWith('abcde');
  });
});
describe('ImagePicker', () => {
  it('marks the selected tile and emits the clicked value', async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(
      <ImagePicker
        ariaLabel="Choose an image"
        value="sun"
        options={[
          { value: 'sun', label: 'Sun', image: 'data:image/svg+xml,AAA' },
          { value: 'moon', label: 'Moon', image: 'data:image/svg+xml,BBB' },
        ]}
        onChange={onChange}
      />,
    );
    expect(screen.getByRole('button', { name: 'Sun' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByRole('button', { name: 'Moon' })).toHaveAttribute('aria-pressed', 'false');
    await user.click(screen.getByRole('button', { name: 'Moon' }));
    expect(onChange).toHaveBeenCalledWith('moon');
  });
});
describe('TrustPluginDialog', () => {
  it('explains the risk, shows the plugin identity and confirms', async () => {
    const user = userEvent.setup();
    const onCancel = vi.fn();
    const onConfirm = vi.fn();
    render(
      <TrustPluginDialog
        pluginName="Focus quote"
        author="Orbit Contributors"
        onCancel={onCancel}
        onConfirm={onConfirm}
      />,
    );
    expect(screen.getByRole('dialog', { name: 'Enable executable plugin?' })).toBeInTheDocument();
    expect(screen.getByText(/Only enable plugins you trust/)).toBeInTheDocument();
    expect(screen.getByText('Focus quote')).toBeInTheDocument();
    expect(screen.getByText('By Orbit Contributors')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Enable anyway' }));
    expect(onConfirm).toHaveBeenCalledTimes(1);
    expect(onCancel).not.toHaveBeenCalled();
  });
  it('cancels without enabling', async () => {
    const user = userEvent.setup();
    const onCancel = vi.fn();
    render(
      <TrustPluginDialog
        pluginName="Focus quote"
        author={null}
        onCancel={onCancel}
        onConfirm={() => undefined}
      />,
    );
    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});
const dropdownSetting: PluginSetting = {
  key: 'mode',
  type: 'dropdown',
  icon: 'grid',
  default: 'compact',
  options: [
    { value: 'compact', label: 'Compact', icon: 'grid' },
    { value: 'wide', label: 'Wide', icon: null },
  ],
};
const textSetting: PluginSetting = {
  key: 'quote',
  type: 'text',
  icon: 'keyboard',
  maxLength: 20,
  default: 'Focus is a habit.',
};
const imageSetting: PluginSetting = {
  key: 'avatar',
  type: 'image',
  icon: 'palette',
  default: 'sun',
  options: [
    { value: 'sun', label: 'Sun', image: 'data:image/svg+xml,AAA' },
    { value: 'moon', label: null, image: 'data:image/svg+xml,BBB' },
  ],
};
describe('PluginSettingControl', () => {
  it('renders a dropdown setting and emits the chosen value', async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(
      <PluginSettingControl
        setting={dropdownSetting}
        value="compact"
        label="Focus quote · mode"
        onChange={onChange}
      />,
    );
    await user.click(screen.getByRole('button', { name: 'Focus quote · mode' }));
    await user.click(screen.getByRole('option', { name: 'Wide' }));
    expect(onChange).toHaveBeenCalledWith('wide');
  });
  it('renders a text setting and persists the draft on blur', async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(
      <PluginSettingControl
        setting={textSetting}
        value="Focus is a habit."
        label="Focus quote · quote"
        onChange={onChange}
      />,
    );
    const input = screen.getByRole('textbox', { name: 'Focus quote · quote' });
    await user.clear(input);
    await user.type(input, 'Breathe');
    await user.tab();
    expect(onChange).toHaveBeenCalledWith('Breathe');
  });
  it('renders an image setting and emits the clicked tile', async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(
      <PluginSettingControl
        setting={imageSetting}
        value="sun"
        label="Focus quote · avatar"
        onChange={onChange}
      />,
    );
    await user.click(screen.getByRole('button', { name: 'moon' }));
    expect(onChange).toHaveBeenCalledWith('moon');
  });
});
