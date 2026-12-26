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
