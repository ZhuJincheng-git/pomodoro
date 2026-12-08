/**
 * Applies the runtime side effects of enabled plugins: ambient audio for
 * `ambient` plugins and CSS variables for `dial` plugins. Mounted once by App.
 */
import { useEffect, useMemo } from 'react';

import { useStore } from '@/hooks/useStore';
import { audio } from '@/lib/audio';
import { resolveAmbient, resolveDial } from '@/plugins/resolve';
import { pluginsStore } from '@/store/plugins';
import { settingsStore } from '@/store/settings';

const DIAL_VARIABLES = [
  '--dial-progress',
  '--dial-break',
  '--dial-track',
  '--dial-ink',
  '--dial-background',
] as const;

export function usePluginRuntime(): void {
  const settings = useStore(settingsStore, (state) => state.settings);
  const installed = useStore(pluginsStore, (state) => state.installed);

  const ambient = useMemo(
    () => (settings ? resolveAmbient(settings, installed) : null),
    [settings, installed],
  );
  const dial = useMemo(
    () => (settings ? resolveDial(settings, installed) : null),
    [settings, installed],
  );

  // The active ambient plugin drives the Web Audio noise generator.
  useEffect(() => {
    if (ambient) {
      audio.setAmbient(ambient.noise, ambient.volume);
    } else {
      audio.setAmbient('off', 0);
    }
  }, [ambient]);

  // Browsers only allow audio after a user gesture.
  useEffect(() => {
    const unlock = (): void => {
      audio.unlock();
    };
    window.addEventListener('pointerdown', unlock);
    window.addEventListener('keydown', unlock);
    return () => {
      window.removeEventListener('pointerdown', unlock);
      window.removeEventListener('keydown', unlock);
    };
  }, []);

  // Dial plugins recolour the timer ring through inherited custom properties.
  useEffect(() => {
    const root = document.documentElement.style;
    const palette = dial?.palette;
    if (palette) {
      root.setProperty('--dial-progress', palette.progress);
      root.setProperty('--dial-break', palette.break);
      root.setProperty('--dial-track', palette.track);
      root.setProperty('--dial-ink', palette.ink);
      root.setProperty('--dial-background', palette.background);
    }
    return () => {
      for (const name of DIAL_VARIABLES) {
        root.removeProperty(name);
      }
    };
  }, [dial]);
}
