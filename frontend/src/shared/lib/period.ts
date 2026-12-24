import { currentLocale, type Locale } from '@/shared/i18n'
import { MONTHS_LONG, MONTHS_SHORT } from './format'

export type Period = 'day' | 'week' | 'month' | 'year'

export interface DateRange {
  from: string
  to: string
}

const pad = (n: number) => String(n).padStart(2, '0')

/** Local calendar date → `YYYY-MM-DD`. */
export function toIsoDate(d: Date): string {
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
}

/** Builds a local date; `new Date(y, m, d)` normalises overflow (day 0 = last day of previous month). */
const ymd = (y: number, monthIndex: number, day: number) => new Date(y, monthIndex, day)

/** Start of the period beginning in month `monthIndex` (overflow-safe): `sd` clamped to the month length. */
function effectiveStart(y: number, monthIndex: number, sd: number): Date {
  const dim = new Date(y, monthIndex + 1, 0).getDate()
  return ymd(y, monthIndex, Math.min(sd, dim))
}

const addDaysDate = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n)

/**
 * Inclusive date range for the period containing `today`.
 * Port of `backend/src/domain/period.rs::range`: weeks start on Monday,
 * months start on `startDay` (1..=31, clamped to the month length: 31 = last day).
 */
export function periodRange(p: Period, today: Date, startDay: number): DateRange {
  const y = today.getFullYear()
  const m = today.getMonth()
  const d = today.getDate()
  switch (p) {
    case 'day':
      return { from: toIsoDate(today), to: toIsoDate(today) }
    case 'week': {
      const offset = (today.getDay() + 6) % 7
      return { from: toIsoDate(ymd(y, m, d - offset)), to: toIsoDate(ymd(y, m, d - offset + 6)) }
    }
    case 'month': {
      const sd = Math.min(31, Math.max(1, Math.trunc(startDay)))
      const startMonth = d >= effectiveStart(y, m, sd).getDate() ? m : m - 1
      return {
        from: toIsoDate(effectiveStart(y, startMonth, sd)),
        to: toIsoDate(addDaysDate(effectiveStart(y, startMonth + 1, sd), -1)),
      }
    }
    case 'year':
      return { from: `${y}-01-01`, to: `${y}-12-31` }
  }
}

/** The device's IANA timezone, or null when the browser does not report a usable one. */
export function deviceTimezone(): string | null {
  try {
    const tz = Intl.DateTimeFormat().resolvedOptions().timeZone
    return tz && tz.includes('/') ? tz : null
  } catch {
    return null
  }
}

/** Today's calendar date in an IANA timezone (invalid zone → Asia/Jakarta), as a local Date. */
export function todayInTimezone(tz: string, now: Date = new Date()): Date {
  let fmt: Intl.DateTimeFormat
  try {
    fmt = new Intl.DateTimeFormat('en-CA', { timeZone: tz })
  } catch {
    fmt = new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Jakarta' })
  }
  const [y, m, d] = fmt.format(now).split('-').map(Number)
  return new Date(y, m - 1, d)
}

/** `YYYY-MM-DD` → local Date (midnight). */
export function fromIsoDate(iso: string): Date {
  const [y, m, d] = iso.split('-').map(Number)
  return new Date(y, m - 1, d)
}

export function addDays(iso: string, n: number): string {
  const d = fromIsoDate(iso)
  return toIsoDate(new Date(d.getFullYear(), d.getMonth(), d.getDate() + n))
}

/** Anchor date inside the period before (`-1`) or after (`1`) the one containing `anchor`. */
export function shiftPeriod(p: Period, anchor: string, dir: -1 | 1, startDay: number): string {
  const r = periodRange(p, fromIsoDate(anchor), startDay)
  return dir < 0 ? addDays(r.from, -1) : addDays(r.to, 1)
}

/** `YYYY-MM-DD` → `25 Des 2026` / `25 Dec 2026`. */
export function formatShortDate(iso: string, locale: Locale = currentLocale()): string {
  const a = fromIsoDate(iso)
  return `${a.getDate()} ${MONTHS_SHORT[locale][a.getMonth()]} ${a.getFullYear()}`
}

/**
 * `Desember 2026`, `25 Nov – 24 Des 2026`, `24 Desember 2026`, `2026`
 * (en: `December 2026`, `25 Nov – 24 Dec 2026`, `24 December 2026`).
 */
export function periodLabel(p: Period, r: DateRange, locale: Locale = currentLocale()): string {
  const long = MONTHS_LONG[locale]
  const short = MONTHS_SHORT[locale]
  const a = fromIsoDate(r.from)
  const b = fromIsoDate(r.to)
  if (p === 'year') return String(a.getFullYear())
  if (p === 'day') return `${a.getDate()} ${long[a.getMonth()]} ${a.getFullYear()}`
  const lastDay = new Date(b.getFullYear(), b.getMonth() + 1, 0).getDate()
  if (
    p === 'month' &&
    a.getDate() === 1 &&
    b.getDate() === lastDay &&
    a.getMonth() === b.getMonth()
  )
    return `${long[a.getMonth()]} ${a.getFullYear()}`
  const end = `${b.getDate()} ${short[b.getMonth()]} ${b.getFullYear()}`
  if (a.getFullYear() !== b.getFullYear())
    return `${a.getDate()} ${short[a.getMonth()]} ${a.getFullYear()} – ${end}`
  if (a.getMonth() !== b.getMonth()) return `${a.getDate()} ${short[a.getMonth()]} – ${end}`
  return `${a.getDate()} – ${end}`
}
