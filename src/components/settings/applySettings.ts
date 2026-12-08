/** Persists a settings patch and turns a failure into a translated toast. */
import type { TFunction } from '@/i18n';
import { patchSettings } from '@/store/settings';
import { pushToast } from '@/store/ui';
import type { AppSettings } from '@/types/contract';

/**
 * Optimistic write shared by every settings row. `patchSettings` already rolls
 * back on failure, so the only thing left to do here is tell the user.
 */
export async function applySettings(t: TFunction, patch: Partial<AppSettings>): Promise<void> {
  try {
    await patchSettings(patch);
  } catch (error) {
    console.error('[settings] could not save settings', error);
    pushToast(t('toast.settingsFailed'), 'error');
  }
}
