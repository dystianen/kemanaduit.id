import type { DebtList, Goal, Wallet } from '@/shared/api/types'

export interface NetWorth {
  /** Sum of wallet balances (savings kept in wallets included). */
  wallets: number
  /** Still owed to you. */
  receivable: number
  /** Saved for goals tracked on their own (outside any wallet). */
  separateGoals: number
  /** Still owed by you. */
  payable: number
  assets: number
  net: number
}

/** Everything you have minus what you owe. Goal money inside wallets is not counted twice. */
export function netWorth(wallets: Wallet[], debts: DebtList | undefined, goals: Goal[]): NetWorth {
  const w = wallets.reduce((s, x) => s + x.balance, 0)
  const receivable = debts?.totals.owed_to_you ?? 0
  const payable = debts?.totals.you_owe ?? 0
  const separateGoals = goals
    .filter((g) => g.wallet == null)
    .reduce((s, g) => s + Math.max(0, g.saved_amount), 0)
  const assets = w + receivable + separateGoals
  return { wallets: w, receivable, separateGoals, payable, assets, net: assets - payable }
}
