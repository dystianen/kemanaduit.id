import { describe, expect, it } from 'vitest'
import {
  allocationSegments,
  compactRupiah,
  formatPercent,
  toCumulative,
  toMonthly,
} from '@/features/reports/lib/series'

describe('series', () => {
  it('toCumulative keeps dates and sums running totals', () => {
    expect(
      toCumulative([
        { date: '2026-12-01', total: 0 },
        { date: '2026-12-02', total: 50_000 },
        { date: '2026-12-03', total: 0 },
        { date: '2026-12-04', total: 20_000 },
      ]),
    ).toEqual([
      { date: '2026-12-01', total: 0 },
      { date: '2026-12-02', total: 50_000 },
      { date: '2026-12-03', total: 50_000 },
      { date: '2026-12-04', total: 70_000 },
    ])
    expect(toCumulative([])).toEqual([])
  })

  it('toMonthly aggregates a year of days into 12 labelled months', () => {
    const days = []
    for (let d = new Date(2026, 0, 1); d.getFullYear() === 2026; d.setDate(d.getDate() + 1)) {
      const iso = `2026-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
      days.push({ date: iso, total: d.getMonth() === 7 ? 1_000 : 0 })
    }
    const months = toMonthly(days)
    expect(months).toHaveLength(12)
    expect(months.map((m) => m.label)).toEqual([
      'Jan',
      'Feb',
      'Mar',
      'Apr',
      'Mei',
      'Jun',
      'Jul',
      'Agu',
      'Sep',
      'Okt',
      'Nov',
      'Des',
    ])
    expect(months[7]).toEqual({ month: '2026-08', label: 'Agu', total: 31_000 })
    expect(months[0].total).toBe(0)
  })

  it('formatPercent rounds to whole percents and shows <1% for tiny shares', () => {
    expect(formatPercent(0.48)).toBe('48%')
    expect(formatPercent(0.4849)).toBe('48%')
    expect(formatPercent(0.4851)).toBe('49%')
    expect(formatPercent(0.01)).toBe('1%')
    expect(formatPercent(0.0099)).toBe('<1%')
    expect(formatPercent(0.0001)).toBe('<1%')
    expect(formatPercent(0)).toBe('0%')
    expect(formatPercent(1)).toBe('100%')
  })

  it('compactRupiah abbreviates axis ticks', () => {
    expect(compactRupiah(0)).toBe('0')
    expect(compactRupiah(50_000)).toBe('50rb')
    expect(compactRupiah(1_200_000)).toBe('1,2jt')
  })

  it('allocationSegments merges shares under 2% into one trailing "Lainnya"', () => {
    const items = [
      { name: 'Makan', total: 600 },
      { name: 'Kecil', total: 15 }, // 1.5 %
      { name: 'Transport', total: 370 },
      { name: 'Mini', total: 15 }, // 1.5 %
    ]
    const segs = allocationSegments(items, ['a', 'b', 'c', 'd'], 'other')
    expect(segs.map((s) => [s.label, s.color, s.indices])).toEqual([
      ['Makan', 'a', [0]],
      ['Transport', 'c', [2]],
      ['Lainnya', 'other', [1, 3]],
    ])
    expect(segs[2].share).toBeCloseTo(0.03)
    expect(segs.reduce((s, x) => s + x.share, 0)).toBeCloseTo(1)
  })

  it('allocationSegments keeps exactly-2% items and returns nothing for a zero total', () => {
    const segs = allocationSegments(
      [
        { name: 'A', total: 98 },
        { name: 'B', total: 2 },
      ],
      ['a', 'b'],
      'o',
    )
    expect(segs.map((s) => s.label)).toEqual(['A', 'B'])
    expect(allocationSegments([{ name: 'A', total: 0 }], ['a'], 'o')).toEqual([])
  })
})
