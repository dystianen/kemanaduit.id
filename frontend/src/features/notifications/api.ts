import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { NotificationFeed } from '@/shared/api/types'

type Gid = MaybeRefOrGetter<number | null | undefined>

/** The header bell. Refreshed after every write (see queryClient) and every 5 minutes. */
export function useNotifications(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['notifications', id],
    queryFn: () => api<NotificationFeed>('GET', `/groups/${id.value}/notifications`),
    enabled: computed(() => id.value != null),
    refetchInterval: 5 * 60_000,
  })
}

export function useMarkNotificationsRead(gid: Gid) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (keys: string[]) => api<void>('POST', '/notifications/read', { keys }),
    // Show them as read right away; the refetch confirms.
    onMutate: (keys) => {
      const key = ['notifications', toValue(gid)]
      const feed = qc.getQueryData<NotificationFeed>(key)
      if (!feed) return
      const items = feed.items.map((n) => (keys.includes(n.key) ? { ...n, read: true } : n))
      qc.setQueryData<NotificationFeed>(key, {
        items,
        unread: items.filter((n) => !n.read).length,
      })
    },
  })
}
