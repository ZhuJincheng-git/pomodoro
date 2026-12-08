/** Cross-cutting helpers that translate an action failure into a toast. */
import { translate, type MessageKey, type TranslateVars } from '@/i18n';
import { settingsStore } from '@/store/settings';
import { pushToast, type ToastTone } from '@/store/ui';
import type { LanguageId } from '@/types/contract';

export function currentLanguage(): LanguageId {
  return settingsStore.get().settings?.language ?? 'en';
}

/** Show a toast translated in the currently selected language. */
export function toastMessage(
  key: MessageKey,
  vars?: TranslateVars,
  tone: ToastTone = 'info',
): void {
  pushToast(translate(currentLanguage(), key, vars), tone);
}

/**
 * Fire-and-forget a timer action, surfacing failures as a non-blocking toast.
 * Timer commands are idempotent and safe to retry with the next interaction.
 */
export function runAction(action: () => Promise<unknown>): void {
  void action().catch((error: unknown) => {
    console.error('[action] failed', error);
    toastMessage('toast.timerFailed', undefined, 'error');
  });
}
