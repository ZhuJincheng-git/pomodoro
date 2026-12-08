/** Typed i18n: a dictionary lookup and `{placeholder}` interpolation. */
import { createContext, useContext, useMemo, type ReactNode } from 'react';

import { en } from '@/i18n/en';
import { zh, type MessageKey, type Messages } from '@/i18n/zh';
import type { LanguageId } from '@/types/contract';

const DICTIONARIES: Record<LanguageId, Messages> = { zh, en };
const LOCALES: Record<LanguageId, string> = { zh: 'zh-CN', en: 'en-US' };

export type TranslateVars = Record<string, string | number>;
export type TFunction = (key: MessageKey, vars?: TranslateVars) => string;

export interface I18nContextValue {
  language: LanguageId;
  locale: string;
  t: TFunction;
}

function interpolate(template: string, vars: TranslateVars | undefined): string {
  if (!vars) {
    return template;
  }
  return template.replace(/\{(\w+)\}/g, (match, key: string) => {
    const value = vars[key];
    return value === undefined ? match : String(value);
  });
}

export function translate(language: LanguageId, key: MessageKey, vars?: TranslateVars): string {
  const dictionary = DICTIONARIES[language] ?? zh;
  return interpolate(dictionary[key] ?? zh[key] ?? key, vars);
}

const fallback: I18nContextValue = {
  language: 'en',
  locale: LOCALES.en,
  t: (key, vars) => translate('en', key, vars),
};

const I18nContext = createContext<I18nContextValue>(fallback);

export function I18nProvider({
  language,
  children,
}: {
  language: LanguageId;
  children: ReactNode;
}): React.JSX.Element {
  const value = useMemo<I18nContextValue>(() => {
    const activeLanguage = language in DICTIONARIES ? language : 'en';
    return {
      language: activeLanguage,
      locale: LOCALES[activeLanguage],
      t: (key, vars) => translate(activeLanguage, key, vars),
    };
  }, [language]);

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nContextValue {
  return useContext(I18nContext);
}

export type { MessageKey };
