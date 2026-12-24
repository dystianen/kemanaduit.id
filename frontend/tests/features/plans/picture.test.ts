import { describe, expect, it } from 'vitest'
import { lastPaymentOn, monthlyAmount } from '@/features/recurring/lib'
import { netWorth } from '@/features/reports/lib/picture'
import type { Goal, Recurring, Wallet } from '@/shared/api/types'

const wallet = (balance: number): Wallet => ({
  id: balance,
  name: 'W',
  kind: 'bank',
  initial_balance: 0,
  aliases: [],
  is_default: false,
  balance,
  reserved: 0,
  savings_goal: null,
})
const goal = (saved: number, wallet: Goal['wallet']): Goal => ({
  id: saved,
  name: 'G',
  icon: '🎯',
  target_amount: 10_000_000,
  saved_amount: saved,
  deadline: null,
  wallet,
  wallet_mode: wallet ? 'earmark' : null,
  created_at: '2026-01-01T00:00:00Z',
})
const rec = (o: Partial<Recurring>): Recurring => ({
  id: 1,
  kind: 'expense',
  amount: 100_000,
  note: 'x',
  category: null,
  wallet: null,
  frequency: 'monthly',
  day: 31,
  month: null,
  next_on: '2026-12-31',
  auto_record: false,
  remind_before: 1,
  active: true,
  created_by: 1,
  created_at: '2026-01-01T00:00:00Z',
  last_recorded_on: null,
  installments: null,
  installments_before: 0,
  installments_paid: 0,
  ...o,
})

describe('netWorth', () => {
  it('adds wallets, receivables and separate goals, minus debts; earmarked goals count once', () => {
    const nw = netWorth(
      [wallet(5_000_000), wallet(-200_000)],
      { totals: { owed_to_you: 300_000, you_owe: 1_000_000 }, items: [] },
      [goal(2_000_000, null), goal(900_000, { id: 1, name: 'BCA' })],
    )
    expect(nw).toEqual({
      wallets: 4_800_000,
      receivable: 300_000,
      separateGoals: 2_000_000,
      payable: 1_000_000,
      assets: 7_100_000,
      net: 6_100_000,
    })
  })
})

describe('recurring helpers', () => {
  it('monthly equivalent of active items', () => {
    expect(
      monthlyAmount(
        [
          rec({}),
          rec({ frequency: 'weekly', amount: 12_000 }),
          rec({ frequency: 'yearly', amount: 1_200_000 }),
          rec({ active: false }),
          rec({ kind: 'income' }),
        ],
        'expense',
      ),
    ).toBe(100_000 + 52_000 + 100_000)
  })

  it('last payment date keeps month ends', () => {
    // 3 left from 31 Dec: Dec, Jan, Feb → 28 Feb.
    expect(lastPaymentOn(rec({ installments: 12, installments_paid: 9 }))).toBe('2027-02-28')
    expect(
      lastPaymentOn(
        rec({ frequency: 'weekly', next_on: '2026-12-28', installments: 4, installments_paid: 2 }),
      ),
    ).toBe('2027-01-04')
    expect(lastPaymentOn(rec({ installments: 3, installments_paid: 3 }))).toBeNull()
    expect(lastPaymentOn(rec({}))).toBeNull()
  })
})
