import { describe, expect, it } from 'vitest'
import { setLocale } from '@/shared/i18n'
import {
  addDays,
  formatShortDate,
  periodLabel,
  periodRange,
  shiftPeriod,
  todayInTimezone,
} from '@/shared/lib/period'

const d = (y: number, m: number, day: number) => new Date(y, m - 1, day)

// Same cases as backend/src/domain/period.rs (Task 4).
describe('periodRange', () => {
  it('month with default start day', () => {
    expect(periodRange('month', d(2026, 12, 24), 1)).toEqual({
      from: '2026-12-01',
      to: '2026-12-31',
    })
  })

  it('month with payday start, before payday', () => {
    expect(periodRange('month', d(2026, 12, 24), 25)).toEqual({
      from: '2026-11-25',
      to: '2026-12-24',
    })
  })

  it('month with payday start, on payday', () => {
    expect(periodRange('month', d(2026, 12, 25), 25)).toEqual({
      from: '2026-12-25',
      to: '2027-01-24',
    })
  })

  it('month in January wraps back to December', () => {
    expect(periodRange('month', d(2027, 1, 10), 25)).toEqual({
      from: '2026-12-25',
      to: '2027-01-24',
    })
  })

  it('clamps the start day to 1..=31', () => {
    expect(periodRange('month', d(2026, 12, 24), 0)).toEqual(
      periodRange('month', d(2026, 12, 24), 1),
    )
    expect(periodRange('month', d(2026, 12, 29), 99)).toEqual(
      periodRange('month', d(2026, 12, 29), 31),
    )
  })

  it('end of month (31) clamps per month', () => {
    expect(periodRange('month', d(2027, 2, 15), 31)).toEqual({
      from: '2027-01-31',
      to: '2027-02-27',
    })
    expect(periodRange('month', d(2027, 2, 28), 31)).toEqual({
      from: '2027-02-28',
      to: '2027-03-30',
    })
    expect(periodRange('month', d(2027, 3, 31), 31)).toEqual({
      from: '2027-03-31',
      to: '2027-04-29',
    })
  })

  it('day 30 in a leap February', () => {
    expect(periodRange('month', d(2028, 2, 29), 30)).toEqual({
      from: '2028-02-29',
      to: '2028-03-29',
    })
  })

  it('week starts on Monday', () => {
    expect(periodRange('week', d(2026, 12, 24), 1)).toEqual({
      from: '2026-12-21',
      to: '2026-12-27',
    })
  })

  it('day is today only', () => {
    expect(periodRange('day', d(2026, 12, 24), 1)).toEqual({ from: '2026-12-24', to: '2026-12-24' })
  })

  it('year is the calendar year', () => {
    expect(periodRange('year', d(2026, 12, 24), 1)).toEqual({
      from: '2026-01-01',
      to: '2026-12-31',
    })
  })
})

describe('todayInTimezone', () => {
  it('uses the calendar date in the given zone', () => {
    const late = todayInTimezone('Asia/Jakarta', new Date('2026-12-24T16:30:00Z'))
    expect([late.getFullYear(), late.getMonth() + 1, late.getDate()]).toEqual([2026, 12, 24])
    const after = todayInTimezone('Asia/Jakarta', new Date('2026-12-24T17:30:00Z'))
    expect([after.getFullYear(), after.getMonth() + 1, after.getDate()]).toEqual([2026, 12, 25])
  })

  it('falls back to Asia/Jakarta for an invalid zone', () => {
    const t = todayInTimezone('Nope/Nowhere', new Date('2026-12-24T17:30:00Z'))
    expect(t.getDate()).toBe(25)
  })
})

describe('period navigation', () => {
  it('addDays crosses month and year boundaries', () => {
    expect(addDays('2026-12-31', 1)).toBe('2027-01-01')
    expect(addDays('2026-03-01', -1)).toBe('2026-02-28')
  })

  it('shiftPeriod moves the anchor into the previous/next period', () => {
    expect(shiftPeriod('month', '2026-12-24', -1, 25)).toBe('2026-11-24')
    expect(shiftPeriod('month', '2026-12-24', 1, 25)).toBe('2026-12-25')
    expect(shiftPeriod('month', '2027-02-15', 1, 31)).toBe('2027-02-28')
    expect(shiftPeriod('month', '2027-02-15', -1, 31)).toBe('2027-01-30')
    expect(shiftPeriod('week', '2026-12-24', 1, 1)).toBe('2026-12-28')
    expect(shiftPeriod('year', '2026-12-24', -1, 1)).toBe('2025-12-31')
    expect(shiftPeriod('day', '2026-12-24', -1, 1)).toBe('2026-12-23')
  })

  it('periodLabel uses Indonesian month names', () => {
    expect(periodLabel('month', { from: '2026-12-01', to: '2026-12-31' })).toBe('Desember 2026')
    expect(periodLabel('month', { from: '2026-11-25', to: '2026-12-24' })).toBe(
      '25 Nov – 24 Des 2026',
    )
    expect(periodLabel('week', { from: '2026-12-21', to: '2026-12-27' })).toBe('21 – 27 Des 2026')
    expect(periodLabel('week', { from: '2026-12-28', to: '2027-01-03' })).toBe(
      '28 Des 2026 – 3 Jan 2027',
    )
    expect(periodLabel('day', { from: '2026-12-24', to: '2026-12-24' })).toBe('24 Desember 2026')
    expect(periodLabel('year', { from: '2026-01-01', to: '2026-12-31' })).toBe('2026')
  })
})

describe('periodLabel / formatShortDate in English', () => {
  it('uses English month names when the locale is en', () => {
    const en = (p: Parameters<typeof periodLabel>[0], from: string, to: string) =>
      periodLabel(p, { from, to }, 'en')
    expect(en('month', '2026-12-01', '2026-12-31')).toBe('December 2026')
    expect(en('month', '2026-11-25', '2026-12-24')).toBe('25 Nov – 24 Dec 2026')
    expect(en('week', '2026-12-28', '2027-01-03')).toBe('28 Dec 2026 – 3 Jan 2027')
    expect(en('day', '2026-05-24', '2026-05-24')).toBe('24 May 2026')
    expect(en('year', '2026-01-01', '2026-12-31')).toBe('2026')
    expect(formatShortDate('2026-08-17', 'en')).toBe('17 Aug 2026')
  })

  it('follows the current UI language by default', () => {
    setLocale('en')
    expect(periodLabel('month', { from: '2026-10-01', to: '2026-10-31' })).toBe('October 2026')
    setLocale('id')
    expect(periodLabel('month', { from: '2026-10-01', to: '2026-10-31' })).toBe('Oktober 2026')
  })
})
