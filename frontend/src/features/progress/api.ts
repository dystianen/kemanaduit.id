import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { Challenge, ChallengeWeek, MemberProgress, Progress } from '@/shared/api/types'

/** Level, XP and streak of the signed-in user (refreshed after every mutation). */
export function useProgress() {
  return useQuery({
    queryKey: ['progress', 'me'],
    queryFn: () => api<Progress>('GET', '/me/progress'),
  })
}

/** Level and streak of each member of a shared group. */
export function useGroupProgress(
  gid: MaybeRefOrGetter<number | null | undefined>,
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['progress', 'group', id],
    queryFn: () => api<MemberProgress[]>('GET', `/groups/${id.value}/progress`),
    enabled: computed(() => id.value != null && toValue(enabled)),
  })
}

/** This week's challenge or the three offers. Under `progress` so every write refreshes it. */
export function useChallenge() {
  return useQuery({
    queryKey: ['progress', 'challenge'],
    queryFn: () => api<ChallengeWeek>('GET', '/me/challenge'),
  })
}

export function usePickChallenge() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (option: number) => api<Challenge>('POST', '/me/challenge', { option }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['progress', 'challenge'] }),
  })
}
