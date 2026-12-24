import { keepPreviousData, useQuery } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api, withQuery } from '@/shared/api/client'
import type {
  Affordability,
  BudgetStatus,
  DailyTotal,
  Insights,
  Overview,
  PeriodTotals,
  Summary,
  TxKind,
} from '@/shared/api/types'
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

/** Budgeted categories with their spending in the range, fullest first. */
export function useBudgets(gid: Gid, range: MaybeRefOrGetter<DateRange>) {
  const id = computed(() => toValue(gid))
  const r = computed(() => ({ ...toValue(range) }))
  return useQuery({
    queryKey: ['budgets', id, r],
    placeholderData: keepPreviousData,
    queryFn: () =>
      api<BudgetStatus[]>('GET', withQuery(`/groups/${id.value}/reports/budgets`, r.value)),
    enabled: computed(() => id.value != null),
  })
}

/** One-off check, not cached: the answer depends on what the user just typed. */
export function checkAfford(gid: number, amount: number, item: string) {
  return api<Affordability>('GET', withQuery(`/groups/${gid}/afford`, { amount, item }))
}

/** Insights for a range vs the period before (under the `summary` key, so it refreshes with it). */
export function useInsights(
  gid: Gid,
  range: MaybeRefOrGetter<DateRange>,
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  const id = computed(() => toValue(gid))
  const r = computed(() => ({ ...toValue(range) }))
  return useQuery({
    queryKey: ['summary', id, 'insights', r],
    placeholderData: keepPreviousData,
    queryFn: () => api<Insights>('GET', withQuery(`/groups/${id.value}/reports/insights`, r.value)),
    enabled: computed(() => id.value != null && toValue(enabled)),
  })
}

/** Income and expense of the last `periods` monthly periods up to the one containing `to`. */
export function useTrend(gid: Gid, to: MaybeRefOrGetter<string>, periods = 6) {
  const id = computed(() => toValue(gid))
  const p = computed(() => ({ to: toValue(to), periods }))
  return useQuery({
    queryKey: ['summary', id, 'trend', p],
    placeholderData: keepPreviousData,
    queryFn: () =>
      api<PeriodTotals[]>('GET', withQuery(`/groups/${id.value}/reports/trend`, p.value)),
    enabled: computed(() => id.value != null),
  })
}
