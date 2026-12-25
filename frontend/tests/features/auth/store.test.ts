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
  telegram_linked: false,
  google_email: null,
  timezone: 'Asia/Jakarta',
  timezone_auto: false,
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

describe('session store timezone sync', () => {
  const tz = (zone: string) =>
    vi
      .spyOn(Intl.DateTimeFormat.prototype, 'resolvedOptions')
      .mockReturnValue({ timeZone: zone } as Intl.ResolvedDateTimeFormatOptions)
  const fetchMock = vi.fn<typeof fetch>()
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
    queryClient.clear()
  })

  it('follows the device when the timezone is automatic', async () => {
    tz('Asia/Jayapura')
    fetchMock.mockImplementation(
      async (_u, init) =>
        new Response(
          JSON.stringify({ ...me, timezone_auto: true, ...JSON.parse(String(init?.body)) }),
          {
            headers: { 'Content-Type': 'application/json' },
          },
        ),
    )
    const session = useSessionStore()
    session.setMe({ ...me, timezone_auto: true })
    await vi.waitFor(() => expect(session.me?.timezone).toBe('Asia/Jayapura'))
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(JSON.parse(String(fetchMock.mock.calls[0]?.[1]?.body))).toEqual({
      timezone: 'Asia/Jayapura',
    })
  })

  it('leaves a hand-picked timezone alone', () => {
    tz('Asia/Jayapura')
    useSessionStore().setMe(me)
    expect(fetchMock).not.toHaveBeenCalled()
  })
})
