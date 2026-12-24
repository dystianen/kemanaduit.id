import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api, withQuery } from '@/shared/api/client'
import type { DailyTotal, Overview, Summary, TxKind } from '@/shared/api/types'
import type { DateRange } from '@/shared/lib/period'

type Gid = MaybeRefOrGetter<number | null | undefined>

export function useOverview(gid: Gid, range: MaybeRefOrGetter<DateRange>) {
  const id = computed(() => toValue(gid))
  const r = computed(() => ({ ...toValue(range) }))
  return useQuery({
    queryKey: ['overview', id, r],
    // Keep showing the previous range while a new period loads (no skeleton flash).
    placeholderData: keepPreviousData,
    queryFn: () => api<Overview>('GET', withQuery(`/groups/${id.value}/reports/overview`, r.value)),
    enabled: computed(() => id.value != null),
  })
}

export function useSummary(gid: Gid, range: MaybeRefOrGetter<DateRange>) {
  const id = computed(() => toValue(gid))
  const r = computed(() => ({ ...toValue(range) }))
  return useQuery({
    queryKey: ['summary', id, r],
    // Keep showing the previous range while a new period loads (no skeleton flash).
    placeholderData: keepPreviousData,
    queryFn: () => api<Summary>('GET', withQuery(`/groups/${id.value}/reports/summary`, r.value)),
    enabled: computed(() => id.value != null),
  })
}

/** One total per day in the range (zero days included). */
export function useDaily(
  gid: Gid,
  params: MaybeRefOrGetter<DateRange & { kind: TxKind }>,
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  const id = computed(() => toValue(gid))
  const p = computed(() => ({ ...toValue(params) }))
  return useQuery({
    queryKey: ['daily', id, p],
    queryFn: () =>
      api<DailyTotal[]>('GET', withQuery(`/groups/${id.value}/reports/daily`, p.value)),
    // Keep the previous bars while the next period loads, so they tween instead of flashing.
    placeholderData: keepPreviousData,
    enabled: computed(() => id.value != null && toValue(enabled)),
  })
}
