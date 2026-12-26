import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { Debt, DebtInput, DebtList, SplitInput, SplitResult } from '@/shared/api/types'

type Gid = MaybeRefOrGetter<number | null | undefined>

export function useDebts(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['debts', id],
    queryFn: () => api<DebtList>('GET', `/groups/${id.value}/debts`),
    enabled: computed(() => id.value != null),
  })
}

/** Debts can move wallet money, so everything that shows balances refreshes too. */
function useInvalidate(gid: Gid) {
  const qc = useQueryClient()
  return () => {
    const g = toValue(gid)
    return Promise.all(
      ['debts', 'transactions', 'wallets', 'overview', 'summary', 'daily'].map((k) =>
        qc.invalidateQueries({ queryKey: [k, g] }),
      ),
    )
  }
}

export function useSaveDebt(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, input }: { id: number | null; input: DebtInput }) =>
      id == null
        ? api<Debt>('POST', `/groups/${toValue(gid)}/debts`, input)
        : api<Debt>('PATCH', `/groups/${toValue(gid)}/debts/${id}`, input),
    onSuccess: invalidate,
  })
}

export function useDeleteDebt(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) => api<void>('DELETE', `/groups/${toValue(gid)}/debts/${id}`),
    onSuccess: invalidate,
  })
}

export interface PayDebtInput {
  id: number
  /** null pays off what is left. */
  amount: number | null
  /** Also record the payment in this wallet; null = not in a wallet. */
  wallet_id: number | null
  paid_on?: string
}

export function usePayDebt(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, ...body }: PayDebtInput) =>
      api<Debt>('POST', `/groups/${toValue(gid)}/debts/${id}/payments`, body),
    onSuccess: invalidate,
  })
}

export function useDeleteDebtPayment(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, payment }: { id: number; payment: number }) =>
      api<Debt>('DELETE', `/groups/${toValue(gid)}/debts/${id}/payments/${payment}`),
    onSuccess: invalidate,
  })
}

/** Split bill: the payer's share becomes an expense, the others' shares receivables. */
export function useSplitBill(gid: Gid) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (input: SplitInput) =>
      api<SplitResult>('POST', `/groups/${toValue(gid)}/splits`, input),
    onSuccess: () => {
      const g = toValue(gid)
      return Promise.all(
        ['debts', 'transactions', 'wallets', 'overview', 'summary', 'daily', 'budgets'].map((k) =>
          qc.invalidateQueries({ queryKey: [k, g] }),
        ),
      )
    },
  })
}
