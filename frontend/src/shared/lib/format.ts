import { currentLocale, type Locale } from '@/shared/i18n'
import { amountsHidden, MASK } from './privacy'

/** Explicit month names (not `Intl`), so output is identical in every browser and in tests. */
export const MONTHS_SHORT: Record<Locale, readonly string[]> = {
  id: ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'],
  en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
}
export const MONTHS_LONG: Record<Locale, readonly string[]> = {
  id: [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
  ],
  en: [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
  ],
}

/** Displayed amount: like `formatRupiahExact`, or `Rp•••••` while amounts are hidden (sign
 *  included, so a deficit doesn't show either). Reactive: templates re-render on toggle. */
export function formatRupiah(n: number): string {
  return amountsHidden.value ? `Rp${MASK}` : formatRupiahExact(n)
}

const SHORT_UNITS: { value: number; label: Record<Locale, string> }[] = [
  { value: 1e12, label: { id: ' T', en: 'T' } },
  { value: 1e9, label: { id: ' M', en: 'B' } },
  { value: 1e6, label: { id: ' jt', en: 'M' } },
]

/** Large amounts shortened for summary figures: under a million as usual (`Rp850.000`), then
 *  `Rp11,12 jt`, `Rp1,5 M` (miliar), `Rp2 T` (triliun); en `Rp11.12M`, `Rp1.5B`, `Rp2T`. At most
 *  two decimals, trailing zeros dropped. Hidden like `formatRupiah`. Lists and forms stay exact. */
export function formatRupiahShort(n: number, locale: Locale = currentLocale()): string {
  if (amountsHidden.value) return `Rp${MASK}`
  const abs = Math.abs(Math.trunc(n))
  if (abs < 1e6) return formatRupiahExact(n)
  const sign = n < 0 ? '-' : ''
  for (let i = 0; i < SHORT_UNITS.length; i++) {
    const unit = SHORT_UNITS[i]!
    if (abs < unit.value) continue
    const scaled = Math.round((abs / unit.value) * 100) / 100
    // 999,999 jt rounds to 1000 jt: say 1 M instead.
    if (scaled >= 1000 && i > 0) return `${sign}Rp1${SHORT_UNITS[i - 1]!.label[locale]}`
    const text = scaled.toFixed(2).replace(/\.?0+$/, '')
    return `${sign}Rp${locale === 'id' ? text.replace('.', ',') : text}${unit.label[locale]}`
  }
  return formatRupiahExact(n)
}

/** `Rp18.000`, `Rp0`, `-Rp5.000` — identical to the backend's `format_rupiah`.
 *  Same in both languages (product decision): the currency format never follows the locale.
 *  Never hidden: for inputs and exports. */
export function formatRupiahExact(n: number): string {
  const digits = Math.abs(Math.trunc(n))
    .toString()
    .replace(/\B(?=(\d{3})+(?!\d))/g, '.')
  return `${n < 0 ? '-' : ''}Rp${digits}`
}

/** `"2026-12-24"` or an RFC3339 timestamp → `"24 Des 2026"` / `"24 Dec 2026"` (timestamps use the local date). */
export function formatDate(iso: string, locale: Locale = currentLocale()): string {
  const dateOnly = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso)
  const [y, m, d] = dateOnly
    ? [Number(dateOnly[1]), Number(dateOnly[2]), Number(dateOnly[3])]
    : (() => {
        const t = new Date(iso)
        return [t.getFullYear(), t.getMonth() + 1, t.getDate()]
      })()
  if (!Number.isFinite(y) || !Number.isFinite(m) || !Number.isFinite(d)) return iso
  return `${d} ${MONTHS_SHORT[locale][m - 1]} ${y}`
}

/** User-typed rupiah amount (`"25.000"`, `"Rp 25.000"`) → 25000; anything else → null. */
export function parseRupiahInput(s: string): number | null {
  const cleaned = s.replace(/^\s*Rp/i, '').replace(/[\s.]/g, '')
  if (!/^\d+$/.test(cleaned)) return null
  const n = Number(cleaned)
  return Number.isSafeInteger(n) ? n : null
}
