import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { api } from '@/shared/api/client'
import type { GroupSummary, Invite, InvitePreview, Member } from '@/shared/api/types'
import { useSessionStore } from '@/features/auth/store'

type Gid = MaybeRefOrGetter<number | null | undefined>

export function useGroups() {
  return useQuery({ queryKey: ['groups'], queryFn: () => api<GroupSummary[]>('GET', '/groups') })
}

export function useMembers(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['members', id],
    queryFn: () => api<Member[]>('GET', `/groups/${id.value}/members`),
    enabled: computed(() => id.value != null),
  })
}

export function useInvites(gid: Gid) {
  const id = computed(() => toValue(gid))
  return useQuery({
    queryKey: ['invites', id],
    queryFn: () => api<Invite[]>('GET', `/groups/${id.value}/invites`),
    enabled: computed(() => id.value != null),
  })
}

/** Public preview of an invite link. */
export function useInvitePreview(token: MaybeRefOrGetter<string>) {
  const t = computed(() => toValue(token))
  return useQuery({
    queryKey: ['invite', t],
    queryFn: () => api<InvitePreview>('GET', `/invites/${encodeURIComponent(t.value)}`),
    enabled: computed(() => t.value !== ''),
    retry: false,
  })
}

/** Group list changes also change `Me.groups`, so the session is refreshed too. */
function useGroupsChanged() {
  const qc = useQueryClient()
  const session = useSessionStore()
  return async () => {
    await Promise.all([qc.invalidateQueries({ queryKey: ['groups'] }), session.refresh()])
  }
}

export function useCreateGroup() {
  const changed = useGroupsChanged()
  return useMutation({
    mutationFn: (name: string) => api<GroupSummary>('POST', '/groups', { name }),
    onSuccess: changed,
  })
}

export function useRenameGroup() {
  const changed = useGroupsChanged()
  return useMutation({
    mutationFn: ({ gid, name }: { gid: number; name: string }) =>
      api<GroupSummary>('PATCH', `/groups/${gid}`, { name }),
    onSuccess: changed,
  })
}

export function useRemoveMember(gid: Gid) {
  const qc = useQueryClient()
  const session = useSessionStore()
  const changed = useGroupsChanged()
  return useMutation({
    mutationFn: (userId: number) =>
      api<void>('DELETE', `/groups/${toValue(gid)}/members/${userId}`),
    onSuccess: async (_, userId) => {
      const id = toValue(gid)
      // Leaving: the group's data is no longer readable (404), so drop it instead of refetching.
      if (userId === session.me?.id) qc.removeQueries({ queryKey: ['members', id] })
      await Promise.all([
        userId === session.me?.id
          ? Promise.resolve()
          : qc.invalidateQueries({ queryKey: ['members', id] }),
        changed(),
      ])
    },
  })
}

export function useCreateInvite(gid: Gid) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (label: string | null) =>
      api<Invite>('POST', `/groups/${toValue(gid)}/invites`, label ? { label } : {}),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['invites', toValue(gid)] }),
  })
}

export function useRevokeInvite(gid: Gid) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (token: string) =>
      api<void>('DELETE', `/groups/${toValue(gid)}/invites/${encodeURIComponent(token)}`),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['invites', toValue(gid)] }),
  })
}

export function useAcceptInvite() {
  const changed = useGroupsChanged()
  return useMutation({
    mutationFn: (token: string) =>
      api<GroupSummary>('POST', `/invites/${encodeURIComponent(token)}/accept`),
    onSuccess: changed,
  })
}

/** Deletes a shared group (owner only). Its data is gone, so group-scoped caches are dropped. */
export function useDeleteGroup() {
  const qc = useQueryClient()
  const session = useSessionStore()
  return useMutation({
    mutationFn: (gid: number) => api<void>('DELETE', `/groups/${gid}`),
    onSuccess: async (_, gid) => {
      qc.removeQueries({ queryKey: ['members', gid] })
      qc.removeQueries({ queryKey: ['invites', gid] })
      await session.refresh()
      await qc.invalidateQueries()
    },
  })
}
