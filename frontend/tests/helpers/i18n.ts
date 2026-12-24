import { config } from '@vue/test-utils'
import { i18n, setLocale, type Locale } from '@/shared/i18n'

/**
 * Installs the app's i18n instance on every `mount()` (via test-utils' global config) and puts
 * it in `locale`. Called from tests/setup.ts with `id` before each test, so string assertions
 * read exactly like the Indonesian UI; a test may switch language with `useLocale('en')`.
 */
export function installI18n(locale: Locale = 'id'): void {
  if (!config.global.plugins.includes(i18n)) config.global.plugins.push(i18n)
  useLocale(locale)
}

/** Switches the shared i18n instance (no storage write). */
export function useLocale(locale: Locale): void {
  setLocale(locale)
}

/** Mount option for tests that build their own `global.plugins` list explicitly. */
export const i18nPlugin = i18n
