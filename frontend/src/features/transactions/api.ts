import { useInfiniteQuery, useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api, withQuery } from '@/shared/api/client'
import type { QuickParse, Tx, TxFilter, TxInput, TxPage, TxPatch } from '@/shared/api/types'

type Gid = MaybeRefOrGetter<number | null | undefined>

/** Cursor-paginated list; `fetchNextPage()` follows `next_cursor`. */
export function useTransactions(gid: Gid, filter: MaybeRefOrGetter<TxFilter>) {
  const id = computed(() => toValue(gid))
  const params = computed(() => ({ ...toValue(filter) }))
  return useInfiniteQuery({
    queryKey: ['transactions', id, params],
    queryFn: ({ pageParam }) =>
      api<TxPage>(
        'GET',
        withQuery(`/groups/${id.value}/transactions`, { ...params.value, cursor: pageParam }),
      ),
    initialPageParam: null as string | null,
    getNextPageParam: (last) => last.next_cursor,
    enabled: computed(() => id.value != null),
  })
}

export function useTransaction(gid: Gid, txId: MaybeRefOrGetter<number | null | undefined>) {
  const id = computed(() => toValue(gid))
  const tid = computed(() => toValue(txId))
  return useQuery({
    queryKey: ['transactions', id, 'detail', tid],
    queryFn: () => api<Tx>('GET', `/groups/${id.value}/transactions/${tid.value}`),
    enabled: computed(() => id.value != null && tid.value != null),
  })
}

/** A transaction changes lists, balances and every report. */
function useInvalidate(gid: Gid) {
  const qc = useQueryClient()
  return () => {
    const id = toValue(gid)
    return Promise.all(
      ['transactions', 'overview', 'summary', 'daily', 'wallets', 'budgets'].map((k) =>
        qc.invalidateQueries({ queryKey: [k, id] }),
      ),
    )
  }
}

export function useCreateTransaction(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (input: TxInput) => api<Tx>('POST', `/groups/${toValue(gid)}/transactions`, input),
    onSuccess: invalidate,
  })
}

export function useUpdateTransaction(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, patch }: { id: number; patch: TxPatch }) =>
      api<Tx>('PATCH', `/groups/${toValue(gid)}/transactions/${id}`, patch),
    onSuccess: invalidate,
  })
}

export function useDeleteTransaction(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) => api<void>('DELETE', `/groups/${toValue(gid)}/transactions/${id}`),
    onSuccess: invalidate,
  })
}

/** Undoes a delete (the server keeps deleted transactions for 30 days). */
export function useRestoreTransaction(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) =>
      api<Tx>('POST', `/groups/${toValue(gid)}/transactions/${id}/restore`),
    onSuccess: invalidate,
  })
}

/** Reads quick-entry text with the bot's parser; saves nothing. */
export function parseQuick(gid: number, text: string) {
  return api<QuickParse>('POST', `/groups/${gid}/quick/parse`, { text })
}

/** "Remember this word" for a category (the bot's learn-keyword answer). */
export function useAddKeyword(gid: Gid) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ categoryId, keyword }: { categoryId: number; keyword: string }) =>
      api<void>('POST', `/groups/${toValue(gid)}/categories/${categoryId}/keywords`, { keyword }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['categories', toValue(gid)] }),
  })
}
