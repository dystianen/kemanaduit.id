import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { Category, CategoryInput } from '@/shared/api/types'

type Gid = MaybeRefOrGetter<number | null | undefined>

export function useCategories(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['categories', id],
    queryFn: () => api<Category[]>('GET', `/groups/${id.value}/categories`),
    enabled: computed(() => id.value != null),
  })
}

/** Category edits change names/colours shown in transactions and reports too. */
function useInvalidate(gid: Gid) {
  const qc = useQueryClient()
  return () => {
    const id = toValue(gid)
    return Promise.all(
      ['categories', 'transactions', 'overview', 'summary', 'budgets'].map((k) =>
        qc.invalidateQueries({ queryKey: [k, id] }),
      ),
    )
  }
}

export function useCreateCategory(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (input: CategoryInput) =>
      api<Category>('POST', `/groups/${toValue(gid)}/categories`, input),
    onSuccess: invalidate,
  })
}

export function useUpdateCategory(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: CategoryInput }) =>
      api<Category>('PATCH', `/groups/${toValue(gid)}/categories/${id}`, input),
    onSuccess: invalidate,
  })
}

export function useDeleteCategory(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: (id: number) => api<void>('DELETE', `/groups/${toValue(gid)}/categories/${id}`),
    onSuccess: invalidate,
  })
}

/** Sets (`amount`) or removes (`null`) a category's monthly budget. */
export function useSetBudget(gid: Gid) {
  const invalidate = useInvalidate(gid)
  return useMutation({
    mutationFn: ({ id, amount }: { id: number; amount: number | null }) =>
      api<Category>('PUT', `/groups/${toValue(gid)}/categories/${id}/budget`, { amount }),
    onSuccess: invalidate,
  })
}
