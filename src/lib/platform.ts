/** First-run heuristics: follow the operating system language and theme. */
import type { LanguageId, ThemeId } from '@/types/contract';

export function detectLanguage(): LanguageId {
  const language = navigator.language?.toLowerCase() ?? '';
  return language.startsWith('zh') ? 'zh' : 'en';
}

export function detectTheme(): ThemeId {
  if (typeof window.matchMedia !== 'function') {
    return 'sunrise';
  }
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'midnight' : 'sunrise';
}
