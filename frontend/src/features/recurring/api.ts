import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { Recurring, RecurringInput, Tx } from '@/shared/api/types'

type Gid = MaybeRefOrGetter<number | null | undefined>

export function useRecurring(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['recurring', id],
    queryFn: () => api<Recurring[]>('GET', `/groups/${id.value}/recurring`),
    enabled: computed(() => id.value != null),
  })
}

function useInvalidate(gid: Gid, withMoney = false) {
  const qc = useQueryClient()
  return () => {
    const g = toValue(gid)
    const keys = withMoney
      ? ['recurring', 'transactions', 'wallets', 'overview', 'summary', 'daily', 'budgets']
      : ['recurring']
    return Promise.all(keys.map((k) => qc.invalidateQueries({ queryKey: [k, g] })))
  }
}

export function useSaveRecurring(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, input }: { id: number | null; input: RecurringInput }) =>
      id == null
        ? api<Recurring>('POST', `/groups/${toValue(gid)}/recurring`, input)
        : api<Recurring>('PATCH', `/groups/${toValue(gid)}/recurring/${id}`, input),
    onSuccess: invalidate,
  })
}

export function useDeleteRecurring(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) => api<void>('DELETE', `/groups/${toValue(gid)}/recurring/${id}`),
    onSuccess: invalidate,
  })
}

/** Records the pending occurrence now and moves the schedule on. */
export function useRecordRecurring(gid: Gid) {
  const invalidate = useInvalidate(gid, true)
  return useMutation({
    mutationFn: (id: number) =>
      api<{ recurring: Recurring; transaction: Tx | null }>(
        'POST',
        `/groups/${toValue(gid)}/recurring/${id}/record`,
      ),
    onSuccess: invalidate,
  })
}

/** Skips the pending occurrence without recording it. */
export function useSkipRecurring(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) =>
      api<Recurring>('POST', `/groups/${toValue(gid)}/recurring/${id}/skip`),
    onSuccess: invalidate,
  })
}

/** Same body as an existing item, for quick toggles (pause/resume). */
export function toInput(r: Recurring, patch: Partial<RecurringInput> = {}): RecurringInput {
  return {
    kind: r.kind,
    amount: r.amount,
    note: r.note,
    category_id: r.category?.id ?? null,
    wallet_id: r.wallet?.id ?? null,
    frequency: r.frequency,
    next_on: r.next_on,
    auto_record: r.auto_record,
    remind_before: r.remind_before,
    active: r.active,
    installments: r.installments,
    installments_before: r.installments_before,
    ...patch,
  }
}
