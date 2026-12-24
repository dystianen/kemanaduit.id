import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import { queryClient } from '@/shared/api/queryClient'
import type { Me } from '@/shared/api/types'
import { currentLocale, LOCALE_KEY } from '@/shared/i18n'

const me: Me = {
  id: 7,
  display_name: 'Budi',
  telegram_username: null,
  timezone: 'Asia/Jakarta',
  period_start_day: 1,
  language: 'id',
  reminder_enabled: true,
  reminder_hour: 20,
  weekly_summary: true,
  active_group_id: 1,
  groups: [],
}

describe('session store clear()', () => {
  beforeEach(() => setActivePinia(createPinia()))
  afterEach(() => queryClient.clear())

  it('keeps public cached data when no user was ever loaded (guest 401 on a public page)', () => {
    queryClient.setQueryData(['invite', 'tok'], { group_name: 'Keluarga' })
    useSessionStore().clear()
    expect(queryClient.getQueryData(['invite', 'tok'])).toEqual({ group_name: 'Keluarga' })
  })

  it("drops the cache once a user's data may be in it", () => {
    const session = useSessionStore()
    session.setMe(me)
    queryClient.setQueryData(['groups'], [{ id: 1 }])
    session.clear()
    expect(queryClient.getQueryData(['groups'])).toBeUndefined()
  })
})

describe('session store language', () => {
  beforeEach(() => setActivePinia(createPinia()))
  afterEach(() => {
    queryClient.clear()
    vi.restoreAllMocks()
  })

  it('setMe applies me.language, remembers it and sets <html lang>', () => {
    useSessionStore().setMe({ ...me, language: 'en' })
    expect(currentLocale()).toBe('en')
    expect(localStorage.getItem(LOCALE_KEY)).toBe('en')
    expect(document.documentElement.lang).toBe('en')
  })

  it('refetches server-localized data when the same user changes language', () => {
    const session = useSessionStore()
    session.setMe(me)
    const invalidate = vi.spyOn(queryClient, 'invalidateQueries')
    session.setMe({ ...me, display_name: 'Budi S.' })
    expect(invalidate).not.toHaveBeenCalled()
    session.setMe({ ...me, language: 'en' })
    expect(invalidate).toHaveBeenCalledTimes(1)
  })
})
