import { createI18n } from 'vue-i18n'
import en from '@/locales/en.json'
import id from '@/locales/id.json'

/**
 * UI language. Both catalogues are small and precompiled (@intlify/unplugin-vue-i18n), so they
 * ship in the entry chunk and switching is synchronous; the runtime has no message compiler.
 */
export type Locale = 'id' | 'en'
export const LOCALES: readonly Locale[] = ['id', 'en']

/** Logged-out language preference (login, magic link, invite pages); also mirrors `me.language`. */
export const LOCALE_KEY = 'ct:locale'

export type MessageSchema = typeof id

export const i18n = createI18n<[MessageSchema], Locale, false>({
  legacy: false,
  locale: 'id',
  fallbackLocale: 'id',
  messages: { id, en },
  missingWarn: import.meta.env.DEV,
  fallbackWarn: import.meta.env.DEV,
})

/** Translate outside components (stores, API client, plain TS). Reactive inside computed/templates. */
export const t = i18n.global.t

/** `'en'`, `'en-GB'`, `'EN'` → `en`; `'id'`, `'id-ID'` → `id`; anything else → null. */
export function normalizeLocale(value: unknown): Locale | null {
  if (typeof value !== 'string') return null
  const v = value.trim().toLowerCase()
  if (v === 'en' || v.startsWith('en-')) return 'en'
  if (v === 'id' || v.startsWith('id-') || v === 'in') return 'id'
  return null
}

type LocaleStorage = Pick<Storage, 'getItem' | 'setItem'>

function defaultStorage(): LocaleStorage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage
  } catch {
    return null
  }
}

export function readStoredLocale(storage = defaultStorage()): Locale | null {
  try {
    return normalizeLocale(storage?.getItem(LOCALE_KEY))
  } catch {
    return null
  }
}

export function storeLocale(locale: Locale, storage = defaultStorage()): void {
  try {
    storage?.setItem(LOCALE_KEY, locale)
  } catch {
    // Storage disabled: the choice lasts for this visit only.
  }
}

const browserLanguage = () => (typeof navigator === 'undefined' ? '' : (navigator.language ?? ''))

/** Logged-out language: the stored preference, else the browser (`en*` → en, otherwise id). */
export function detectLocale(
  storage = defaultStorage(),
  navigatorLanguage: string = browserLanguage(),
): Locale {
  return (
    readStoredLocale(storage) ??
    (navigatorLanguage.trim().toLowerCase().startsWith('en') ? 'en' : 'id')
  )
}

/** Sent as `language` on login: only used by the server when it creates the account. */
export function loginLanguage(storage = defaultStorage()): string {
  return readStoredLocale(storage) ?? (browserLanguage() || currentLocale())
}

export function currentLocale(): Locale {
  return i18n.global.locale.value
}

/** BCP 47 tag for `Intl` / `toLocaleString`. */
export function intlTag(locale: Locale = currentLocale()): string {
  return locale === 'en' ? 'en-US' : 'id-ID'
}

/**
 * Switches the UI language without a reload and updates `<html lang>`. With `persist`, the
 * choice is also remembered for logged-out pages. Returns whether the language changed.
 */
export function setLocale(locale: Locale, opts: { persist?: boolean } = {}): boolean {
  const changed = i18n.global.locale.value !== locale
  i18n.global.locale.value = locale
  if (typeof document !== 'undefined') document.documentElement.lang = locale
  if (opts.persist) storeLocale(locale)
  return changed
}

/** Startup: applies the logged-out language until `/me` tells us the account's language. */
export function initLocale(): Locale {
  const locale = detectLocale()
  setLocale(locale)
  return locale
}
