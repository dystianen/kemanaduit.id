import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { Transfer, TransferInput, Wallet, WalletInput } from '@/shared/api/types'

type Gid = MaybeRefOrGetter<number | null | undefined>

export function useWallets(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['wallets', id],
    queryFn: () => api<Wallet[]>('GET', `/groups/${id.value}/wallets`),
    enabled: computed(() => id.value != null),
  })
}

/** Wallet edits change balances/names shown in the overview and transaction rows too. */
function useInvalidate(gid: Gid) {
  const qc = useQueryClient()
  return () => {
    const id = toValue(gid)
    return Promise.all(
      ['wallets', 'overview', 'transactions'].map((k) =>
        qc.invalidateQueries({ queryKey: [k, id] }),
      ),
    )
  }
}

export function useCreateWallet(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (input: WalletInput) =>
      api<Wallet>('POST', `/groups/${toValue(gid)}/wallets`, input),
    onSuccess: invalidate,
  })
}

export function useUpdateWallet(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: WalletInput }) =>
      api<Wallet>('PATCH', `/groups/${toValue(gid)}/wallets/${id}`, input),
    onSuccess: invalidate,
  })
}

export function useDeleteWallet(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) => api<void>('DELETE', `/groups/${toValue(gid)}/wallets/${id}`),
    onSuccess: invalidate,
  })
}

// ---- Transfers between wallets -------------------------------------------------------------

export function useTransfers(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['transfers', id],
    queryFn: () => api<Transfer[]>('GET', `/groups/${id.value}/transfers`),
    enabled: computed(() => id.value != null),
  })
}

/** Transfers in a date range, for the transactions history (`enabled` false = not needed). */
export function useTransferHistory(
  gid: Gid,
  range: MaybeRefOrGetter<{ from: string | null; to: string | null }>,
  enabled: MaybeRefOrGetter<boolean>,
) {
  const id = computed(() => toValue(gid))
  const params = computed(() => {
    const r = toValue(range)
    const q = new URLSearchParams({ limit: '500' })
    if (r.from) q.set('from', r.from)
    if (r.to) q.set('to', r.to)
    return q.toString()
  })
  return useQuery({
    queryKey: ['transfers', id, params],
    queryFn: () => api<Transfer[]>('GET', `/groups/${id.value}/transfers?${params.value}`),
    enabled: computed(() => id.value != null && toValue(enabled)),
  })
}

/** Transfers move balances; their fee is an expense (transactions, reports, budgets). */
function useInvalidateTransfers(gid: Gid) {
  const qc = useQueryClient()
  return () => {
    const id = toValue(gid)
    return Promise.all(
      ['transfers', 'wallets', 'overview', 'transactions', 'summary', 'daily', 'budgets'].map((k) =>
        qc.invalidateQueries({ queryKey: [k, id] }),
      ),
    )
  }
}

export function useCreateTransfer(gid: Gid) {
  const invalidate = useInvalidateTransfers(gid)
  return useMutation({
    mutationFn: (input: TransferInput) =>
      api<Transfer>('POST', `/groups/${toValue(gid)}/transfers`, input),
    onSuccess: invalidate,
  })
}

export function useUpdateTransfer(gid: Gid) {
  const invalidate = useInvalidateTransfers(gid)
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: TransferInput }) =>
      api<Transfer>('PATCH', `/groups/${toValue(gid)}/transfers/${id}`, input),
    onSuccess: invalidate,
  })
}

export function useDeleteTransfer(gid: Gid) {
  const invalidate = useInvalidateTransfers(gid)
  return useMutation({
    mutationFn: (id: number) => api<void>('DELETE', `/groups/${toValue(gid)}/transfers/${id}`),
    onSuccess: invalidate,
  })
}
