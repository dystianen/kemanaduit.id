import type { Recurring } from '@/shared/api/types'

/** Whole days from `from` to `to` (`YYYY-MM-DD`), negative when `to` is earlier. */
export function daysBetween(from: string, to: string): number {
  return Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000)
}

/** Every payment of an installment plan is made. */
export const isPaidOff = (r: Recurring) =>
  r.installments != null && r.installments_paid >= r.installments

/** Payments still to make (null for open-ended items). */
export const paymentsLeft = (r: Recurring) =>
  r.installments == null ? null : Math.max(0, r.installments - r.installments_paid)

export type BillStatus = 'overdue' | 'due' | 'upcoming' | 'paid'

export interface Bill {
  item: Recurring
  status: BillStatus
  /** Days until the due date (negative = overdue); 0 for paid. */
  days: number
}

/**
 * This period's bills: unpaid ones due up to `periodEnd` (overdue first) and
 * those already paid since `periodStart`. Expenses only; income is not a bill.
 */
export function billsFor(
  items: Recurring[],
  today: string,
  periodStart: string,
  periodEnd: string,
): Bill[] {
  const unpaid: Bill[] = []
  const paid: Bill[] = []
  for (const r of items) {
    if (r.kind !== 'expense') continue
    if (r.active && r.next_on <= periodEnd) {
      const days = daysBetween(today, r.next_on)
      unpaid.push({ item: r, status: days < 0 ? 'overdue' : days <= 3 ? 'due' : 'upcoming', days })
    } else if (r.last_recorded_on && r.last_recorded_on >= periodStart) {
      paid.push({ item: r, status: 'paid', days: 0 })
    }
  }
  unpaid.sort((a, b) => a.days - b.days || a.item.id - b.item.id)
  return [...unpaid, ...paid]
}

/** Rough monthly total of active items of a kind (weekly × 52/12, yearly ÷ 12). */
export function monthlyAmount(items: Recurring[], kind: 'income' | 'expense'): number {
  return Math.round(
    items
      .filter((r) => r.active && r.kind === kind)
      .reduce((sum, r) => {
        const f = r.frequency === 'weekly' ? 52 / 12 : r.frequency === 'yearly' ? 1 / 12 : 1
        return sum + r.amount * f
      }, 0),
  )
}

/** Date of the last payment of an active installment plan (`YYYY-MM-DD`). */
export function lastPaymentOn(r: Recurring): string | null {
  const left = paymentsLeft(r)
  if (left == null || left === 0) return null
  const [y, m, d] = r.next_on.split('-').map(Number) as [number, number, number]
  const steps = left - 1
  let date: Date
  if (r.frequency === 'weekly') date = new Date(Date.UTC(y, m - 1, d + 7 * steps))
  else {
    const months = r.frequency === 'monthly' ? steps : steps * 12
    const first = new Date(Date.UTC(y, m - 1 + months, 1))
    const lastDay = new Date(
      Date.UTC(first.getUTCFullYear(), first.getUTCMonth() + 1, 0),
    ).getUTCDate()
    first.setUTCDate(Math.min(r.day, lastDay))
    date = first
  }
  return date.toISOString().slice(0, 10)
}
