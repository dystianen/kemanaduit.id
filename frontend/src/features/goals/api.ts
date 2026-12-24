import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { Goal, GoalEntry, GoalInput } from '@/shared/api/types'

type Gid = MaybeRefOrGetter<number | null | undefined>

export function useGoals(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['goals', id],
    queryFn: () => api<Goal[]>('GET', `/groups/${id.value}/goals`),
    enabled: computed(() => id.value != null),
  })
}

/** History of one goal (newest first); only fetched while `goalId` is set. */
export function useGoalEntries(gid: Gid, goalId: MaybeRefOrGetter<number | null>) {
  const id = computed(() => toValue(gid))
  const g = computed(() => toValue(goalId))
  return useQuery({
    queryKey: ['goals', id, 'entries', g],
    queryFn: () => api<GoalEntry[]>('GET', `/groups/${id.value}/goals/${g.value}/entries`),
    enabled: computed(() => id.value != null && g.value != null),
  })
}

/** Goals kept in wallets change wallet balances, reserves and transfers too. */
function useInvalidate(gid: Gid) {
  const qc = useQueryClient()
  return () => {
    const id = toValue(gid)
    return Promise.all(
      ['goals', 'wallets', 'transfers', 'overview'].map((k) =>
        qc.invalidateQueries({ queryKey: [k, id] }),
      ),
    )
  }
}

export function useSaveGoal(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, input }: { id: number | null; input: GoalInput }) =>
      id == null
        ? api<Goal>('POST', `/groups/${toValue(gid)}/goals`, input)
        : api<Goal>('PATCH', `/groups/${toValue(gid)}/goals/${id}`, input),
    onSuccess: invalidate,
  })
}

export function useDeleteGoal(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) => api<void>('DELETE', `/groups/${toValue(gid)}/goals/${id}`),
    onSuccess: invalidate,
  })
}

/** Deposit (`amount > 0`) or withdrawal (`amount < 0`). */
export function useAddGoalEntry(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({
      id,
      ...body
    }: {
      id: number
      amount: number
      note: string
      /** Dedicated savings wallet: where the money comes from / goes to. */
      wallet_id?: number | null
    }) => api<Goal>('POST', `/groups/${toValue(gid)}/goals/${id}/entries`, body),
    onSuccess: invalidate,
  })
}

export function useDeleteGoalEntry(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, entry }: { id: number; entry: number }) =>
      api<Goal>('DELETE', `/groups/${toValue(gid)}/goals/${id}/entries/${entry}`),
    onSuccess: invalidate,
  })
}
