import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { ApiError } from '@/shared/api/client'
import { queryClient } from '@/shared/api/queryClient'
import type { GroupSummary, Me, TelegramAuthPayload } from '@/shared/api/types'
import { deviceTimezone } from '@/shared/lib/period'
import { currentLocale, loginLanguage, normalizeLocale, setLocale, t } from '@/shared/i18n'
import { authApi } from './api'

export const useSessionStore = defineStore('session', () => {
  const me = ref<Me | null>(null)
  /** True once the server has told us whether we are logged in (so a guest is not re-checked). */
  let known = false
  let pending: Promise<Me | null> | null = null
  let requestSeq = 0
  /** Id of the user whose data is in the query cache (survives `clear()`). */
  let cachedUserId: number | null = null
  /** Message of the last failed `/me` load that was not a 401 (network/5xx). */
  const loadError = ref<string | null>(null)

  const activeGroup = computed<GroupSummary | null>(() => {
    const m = me.value
    if (!m) return null
    return m.groups.find((g) => g.id === m.active_group_id) ?? m.groups[0] ?? null
  })

  /** Fetches `/me` once and caches it (concurrent calls share one request).
   *  Resolves null when not logged in (401); other errors throw and set `loadError`. */
  function load(): Promise<Me | null> {
    if (me.value || known) return Promise.resolve(me.value)
    pending ??= refresh().finally(() => {
      pending = null
    })
    return pending
  }

  /** Always starts a new `/me` request (e.g. after joining a group or to retry). */
  async function refresh(): Promise<Me | null> {
    const seq = ++requestSeq
    try {
      const m = await authApi.me()
      if (seq === requestSeq) {
        known = true
        loadError.value = null
        setMe(m)
      }
      return m
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) {
        if (seq === requestSeq) {
          known = true
          loadError.value = null
          me.value = null
        }
        return null
      }
      if (seq === requestSeq) {
        loadError.value = e instanceof ApiError ? e.message : t('auth.sessionFailed')
      }
      throw e
    }
  }

  /** Sets the user; drops cached server data if it belonged to someone else.
   *  Applies the account's language (and remembers it for logged-out pages); when it changes
   *  for the same user, cached server-localized data is refetched. */
  function setMe(m: Me) {
    const sameUser = cachedUserId === m.id
    if (cachedUserId !== null && !sameUser) queryClient.clear()
    cachedUserId = m.id
    known = true
    me.value = m
    const changed = setLocale(normalizeLocale(m.language) ?? currentLocale(), { persist: true })
    if (changed && sameUser) void queryClient.invalidateQueries()
    syncTimezone(m)
  }

  let syncing = false
  /** With an automatic timezone, quietly follows the device (e.g. after travelling), so
   *  "today", reminders and bot dates match where the user is. Failures are ignored. */
  function syncTimezone(m: Me) {
    const tz = deviceTimezone()
    if (!m.timezone_auto || !tz || tz === m.timezone || syncing) return
    syncing = true
    authApi
      .patchMe({ timezone: tz })
      .then((updated) => {
        if (me.value?.id === updated.id) setMe(updated)
      })
      .catch(() => {})
      .finally(() => {
        syncing = false
      })
  }

  async function loginTelegram(payload: TelegramAuthPayload) {
    setMe(await authApi.telegram(payload, loginLanguage()))
  }

  async function loginGoogle(credential: string) {
    setMe(await authApi.google(credential, loginLanguage()))
  }

  /** Connects Google to the signed-in account (may switch to the account that owns it). */
  async function linkGoogle(credential: string) {
    setMe(await authApi.linkGoogle(credential))
  }

  async function loginMagic(token: string) {
    setMe(await authApi.magic(token))
  }

  async function devLogin(telegramId: number, name: string) {
    setMe(await authApi.devLogin(telegramId, name, loginLanguage()))
  }

  /** Forgets the user and every cached server response.
   *  A guest's cache holds only public data (config, invite preview) and is kept, so a
   *  401 on a public page does not wipe its in-flight queries. */
  function clear() {
    known = true
    me.value = null
    if (cachedUserId !== null) queryClient.clear()
    cachedUserId = null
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
    loadError,
    activeGroup,
    load,
    refresh,
    setMe,
    loginTelegram,
    loginGoogle,
    linkGoogle,
    loginMagic,
    devLogin,
    logout,
    clear,
    switchGroup,
  }
})
