/** Reflect the persisted theme and language onto the document element. */
import { useEffect } from 'react';

import type { AppSettings } from '@/types/contract';

export function useDocumentChrome(settings: AppSettings | null): void {
  const theme = settings?.theme ?? 'sunrise';
  const language = settings?.language ?? 'en';

  useEffect(() => {
    const root = document.documentElement;
    root.dataset.theme = theme;
    root.lang = language === 'zh' ? 'zh-CN' : 'en';
  }, [theme, language]);
}
