import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { Wallet, WalletInput } from '@/shared/api/types'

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
