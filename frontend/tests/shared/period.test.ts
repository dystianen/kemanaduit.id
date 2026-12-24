import { describe, expect, it } from 'vitest'
import { periodRange, todayInTimezone } from '@/shared/lib/period'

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

  it('clamps the start day to 1..=28', () => {
    expect(periodRange('month', d(2026, 12, 24), 0)).toEqual(
      periodRange('month', d(2026, 12, 24), 1),
    )
    expect(periodRange('month', d(2026, 12, 29), 99)).toEqual(
      periodRange('month', d(2026, 12, 29), 28),
    )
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
