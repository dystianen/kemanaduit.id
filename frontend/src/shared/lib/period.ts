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

/**
 * Inclusive date range for the period containing `today`.
 * Port of `backend/src/domain/period.rs::range`: weeks start on Monday,
 * months start on `startDay` (clamped to 1..=28).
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
      const sd = Math.min(28, Math.max(1, Math.trunc(startDay)))
      const startMonth = d >= sd ? m : m - 1
      return {
        from: toIsoDate(ymd(y, startMonth, sd)),
        to: toIsoDate(ymd(y, startMonth + 1, sd - 1)),
      }
    }
    case 'year':
      return { from: `${y}-01-01`, to: `${y}-12-31` }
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
