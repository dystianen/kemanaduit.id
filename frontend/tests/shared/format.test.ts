import { describe, expect, it } from 'vitest'
import { formatDate, formatRupiah, parseRupiahInput } from '@/shared/lib/format'

describe('formatRupiah', () => {
  it('matches the backend format', () => {
    expect(formatRupiah(18000)).toBe('Rp18.000')
    expect(formatRupiah(0)).toBe('Rp0')
    expect(formatRupiah(-5000)).toBe('-Rp5.000')
    expect(formatRupiah(1500000)).toBe('Rp1.500.000')
    expect(formatRupiah(999)).toBe('Rp999')
  })
})

describe('parseRupiahInput', () => {
  it('parses dotted thousands', () => {
    expect(parseRupiahInput('25.000')).toBe(25000)
    expect(parseRupiahInput('Rp 1.250.000')).toBe(1250000)
    expect(parseRupiahInput(' 700 ')).toBe(700)
  })

  it('rejects anything that is not a whole rupiah amount', () => {
    expect(parseRupiahInput('abc')).toBeNull()
    expect(parseRupiahInput('')).toBeNull()
    expect(parseRupiahInput('12,5')).toBeNull()
    expect(parseRupiahInput('-5000')).toBeNull()
  })
})

describe('formatDate', () => {
  it('formats a date-only string in Indonesian', () => {
    expect(formatDate('2026-12-24')).toBe('24 Des 2026')
    expect(formatDate('2027-05-01')).toBe('1 Mei 2027')
  })

  it('formats an RFC3339 timestamp by its local date', () => {
    const iso = new Date(2026, 7, 17, 10, 0).toISOString()
    expect(formatDate(iso)).toBe('17 Agu 2026')
  })
})
