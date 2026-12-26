import type { DailyTotal } from '@/shared/api/types'
import { currentLocale, intlTag, t, type Locale } from '@/shared/i18n'
import { MONTHS_SHORT } from '@/shared/lib/format'
import { amountsHidden, MASK } from '@/shared/lib/privacy'

/** Running sum of daily totals: `[5, 0, 3]` → `[5, 5, 8]` (dates kept). */
export function toCumulative(points: DailyTotal[]): DailyTotal[] {
  let sum = 0
  return points.map((p) => ({ date: p.date, total: (sum += p.total) }))
}

export interface MonthlyTotal {
  /** `YYYY-MM`. */
  month: string
  /** Short month in the UI language: `Jan` … `Des` / `Dec`. */
  label: string
  total: number
}

/** Daily totals → one total per calendar month, in order of first appearance. */
export function toMonthly(points: DailyTotal[], locale: Locale = currentLocale()): MonthlyTotal[] {
  const out: MonthlyTotal[] = []
  for (const p of points) {
    const month = p.date.slice(0, 7)
    const last = out[out.length - 1]
    if (last?.month === month) last.total += p.total
    else
      out.push({
        month,
        label: MONTHS_SHORT[locale][Number(month.slice(5, 7)) - 1] ?? month,
        total: p.total,
      })
  }
  return out
}

/** Share (0…1) → `48%` with no decimals; `<1%` for a non-zero share under 1 %. */
export function formatPercent(share: number): string {
  if (!(share > 0)) return '0%'
  if (share < 0.01) return '<1%'
  return `${Math.round(share * 100)}%`
}

/** Axis ticks: `0`, `50rb`, `1,2jt` (en: `0`, `50k`, `1.2M`). */
export function compactRupiah(n: number, locale: Locale = currentLocale()): string {
  if (amountsHidden.value) return n === 0 ? '0' : MASK
  const [thousand, million] = locale === 'en' ? ['k', 'M'] : ['rb', 'jt']
  if (n >= 1_000_000)
    return `${(n / 1_000_000).toLocaleString(intlTag(locale), { maximumFractionDigits: 1 })}${million}`
  if (n >= 1_000) return `${Math.round(n / 1_000)}${thousand}`
  return String(n)
}

export interface AllocationSegment {
  label: string
  color: string
  /** Share of the grand total, 0…1. */
  share: number
  /** Indexes of the source items this segment covers (several for the merged "Lainnya"). */
  indices: number[]
}

/**
 * Segments of the allocation bar: one per item, except that items with a share under
 * `minShare` merge into a single trailing "Lainnya"/"Other" segment in `otherColor`.
 */
export function allocationSegments(
  items: { name: string; total: number }[],
  colors: string[],
  otherColor: string,
  minShare = 0.02,
): AllocationSegment[] {
  const total = items.reduce((s, c) => s + Math.max(0, c.total), 0)
  if (total <= 0) return []
  const out: AllocationSegment[] = []
  const other: AllocationSegment = {
    label: t('common.other'),
    color: otherColor,
    share: 0,
    indices: [],
  }
  items.forEach((c, i) => {
    const share = Math.max(0, c.total) / total
    if (share <= 0) return
    if (share < minShare) {
      other.share += share
      other.indices.push(i)
    } else out.push({ label: c.name, color: colors[i] ?? otherColor, share, indices: [i] })
  })
  if (other.indices.length) out.push(other)
  return out
}
