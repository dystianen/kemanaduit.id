import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { ApiError } from '@/shared/api/client'
import { queryClient } from '@/shared/api/queryClient'
import type { GroupSummary, Me, TelegramAuthPayload } from '@/shared/api/types'
import { authApi } from './api'

export const useSessionStore = defineStore('session', () => {
  const me = ref<Me | null>(null)
  /** True once the server has told us whether we are logged in (so a guest is not re-checked). */
  let known = false
  let pending: Promise<Me | null> | null = null

  const activeGroup = computed<GroupSummary | null>(() => {
    const m = me.value
    if (!m) return null
    return m.groups.find((g) => g.id === m.active_group_id) ?? m.groups[0] ?? null
  })

  /** Fetches `/me` once and caches it. Resolves null when not logged in (401); other errors throw. */
  function load(): Promise<Me | null> {
    if (me.value || known) return Promise.resolve(me.value)
    return refresh()
  }

  /** Re-fetches `/me` (e.g. after joining or creating a group). */
  function refresh(): Promise<Me | null> {
    pending ??= authApi
      .me()
      .then((m) => {
        known = true
        return (me.value = m)
      })
      .catch((e: unknown) => {
        if (e instanceof ApiError && e.status === 401) {
          known = true
          me.value = null
          return null
        }
        throw e
      })
      .finally(() => {
        pending = null
      })
    return pending
  }

  function setMe(m: Me) {
    me.value = m
  }

  async function loginTelegram(payload: TelegramAuthPayload) {
    setMe(await authApi.telegram(payload))
  }

  async function loginMagic(token: string) {
    setMe(await authApi.magic(token))
  }

  async function devLogin(telegramId: number, name: string) {
    setMe(await authApi.devLogin(telegramId, name))
  }

  /** Forgets the user and every cached server response. */
  function clear() {
    known = true
    me.value = null
    queryClient.clear()
  }

  async function logout() {
    try {
      await authApi.logout()
    } finally {
      clear()
    }
  }

  async function switchGroup(groupId: number) {
    setMe(await authApi.setActiveGroup(groupId))
  }

  return {
    me,
    activeGroup,
    load,
    refresh,
    setMe,
    loginTelegram,
    loginMagic,
    devLogin,
    logout,
    clear,
    switchGroup,
  }
})
