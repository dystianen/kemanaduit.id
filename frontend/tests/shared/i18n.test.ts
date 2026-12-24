import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  currentLocale,
  detectLocale,
  initLocale,
  LOCALE_KEY,
  loginLanguage,
  normalizeLocale,
  readStoredLocale,
  setLocale,
} from '@/shared/i18n'

// Raw text (the JSON imports themselves are precompiled into message functions by the plugin).
const raw = (glob: Record<string, unknown>) => glob as Record<string, string>
const catalogues = raw(
  import.meta.glob('../../src/locales/*.json', { query: '?raw', import: 'default', eager: true }),
)
const sources = raw(
  import.meta.glob(['../../src/**/*.{ts,vue}', '!../../src/locales/**'], {
    query: '?raw',
    import: 'default',
    eager: true,
  }),
)
const load = (name: string) =>
  JSON.parse(catalogues[`../../src/locales/${name}`]) as Record<string, unknown>

/** Every leaf key, dotted (`common.save`). */
function keys(obj: Record<string, unknown>, prefix = ''): string[] {
  return Object.entries(obj).flatMap(([k, v]) =>
    v !== null && typeof v === 'object'
      ? keys(v as Record<string, unknown>, `${prefix}${k}.`)
      : [`${prefix}${k}`],
  )
}

const id = load('id.json')
const en = load('en.json')

describe('locale catalogues', () => {
  it('id.json and en.json have exactly the same keys', () => {
    const idKeys = keys(id).sort()
    const enKeys = keys(en).sort()
    expect(enKeys.filter((k) => !idKeys.includes(k))).toEqual([])
    expect(idKeys.filter((k) => !enKeys.includes(k))).toEqual([])
    expect(idKeys.length).toBeGreaterThan(300)
  })

  it('every message is a non-empty string', () => {
    for (const [name, catalogue] of [
      ['id', id],
      ['en', en],
    ] as const) {
      const get = (path: string) =>
        path.split('.').reduce<unknown>((o, k) => (o as Record<string, unknown>)[k], catalogue)
      for (const k of keys(catalogue)) {
        const v = get(k)
        expect(typeof v === 'string' && v.trim() !== '', `${name}: ${k}`).toBe(true)
      }
    }
  })

  it('every literal key used in src exists', () => {
    const known = new Set(keys(id))
    const used = new Set<string>()
    const literal =
      /\b(?:t|labelKey|titleKey|keypath)\s*(?:\(|:|=)\s*["'`]((?:common|nav|auth|overview|transactions|wallets|categories|summary|groups|invite|settings|pwa|errors)\.[\w.]+)["'`]/g
    expect(Object.keys(sources).length).toBeGreaterThan(80)
    for (const text of Object.values(sources)) {
      for (const m of text.matchAll(literal)) used.add(m[1])
    }
    expect(used.size).toBeGreaterThan(250)
    expect([...used].filter((k) => !known.has(k))).toEqual([])
  })
})

describe('locale detection (logged out)', () => {
  const storage = (value: string | null) => ({
    getItem: (k: string) => (k === LOCALE_KEY ? value : null),
    setItem: () => {},
  })

  it('prefers the stored choice over the browser language', () => {
    expect(detectLocale(storage('en'), 'id-ID')).toBe('en')
    expect(detectLocale(storage('id'), 'en-US')).toBe('id')
  })

  it('falls back to navigator.language: en* → en, anything else → id', () => {
    expect(detectLocale(storage(null), 'en-GB')).toBe('en')
    expect(detectLocale(storage(null), 'en')).toBe('en')
    expect(detectLocale(storage(null), 'id-ID')).toBe('id')
    expect(detectLocale(storage(null), 'nl-NL')).toBe('id')
    expect(detectLocale(storage(null), '')).toBe('id')
  })

  it('ignores a garbage stored value', () => {
    expect(detectLocale(storage('klingon'), 'en-US')).toBe('en')
  })

  it('normalizes language tags', () => {
    expect(normalizeLocale('EN-us')).toBe('en')
    expect(normalizeLocale('id')).toBe('id')
    expect(normalizeLocale('fr')).toBeNull()
    expect(normalizeLocale(undefined)).toBeNull()
  })
})

describe('setLocale', () => {
  it('switches the locale and <html lang>, and persists only when asked', () => {
    expect(setLocale('en')).toBe(true)
    expect(currentLocale()).toBe('en')
    expect(document.documentElement.lang).toBe('en')
    expect(readStoredLocale()).toBeNull()

    expect(setLocale('en', { persist: true })).toBe(false)
    expect(localStorage.getItem(LOCALE_KEY)).toBe('en')
  })
})

describe('initLocale / loginLanguage (real storage and navigator)', () => {
  afterEach(() => vi.restoreAllMocks())

  it('starts from navigator.language when nothing is stored', () => {
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('en-AU')
    expect(initLocale()).toBe('en')
    expect(document.documentElement.lang).toBe('en')
    expect(loginLanguage()).toBe('en-AU')
  })

  it('a stored choice wins over the browser, also for the login request', () => {
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('en-US')
    localStorage.setItem(LOCALE_KEY, 'id')
    expect(initLocale()).toBe('id')
    expect(loginLanguage()).toBe('id')
  })
})
