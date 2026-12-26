import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory } from 'vue-router'
import { createAppRouter, resetSetupOffer, safeRedirect } from '@/app/router'
import { useSessionStore } from '@/features/auth/store'
import { queryClient } from '@/shared/api/queryClient'
import type { Me } from '@/shared/api/types'

const me: Me = {
  id: 1,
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
  active_group_id: 10,
  groups: [{ id: 10, name: 'Pribadi', is_personal: true, role: 'owner', member_count: 1 }],
}

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

describe('router guard', () => {
  const fetchMock = vi.fn<typeof fetch>()

  beforeEach(() => {
    setActivePinia(createPinia())
    vi.stubGlobal('fetch', fetchMock)
    vi.stubGlobal('scrollTo', () => {})
  })

  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    resetSetupOffer()
  })

  it('a new account lands on the setup guide once, then may go anywhere', async () => {
    fetchMock.mockImplementation(async () => json(200, { ...me, onboarded: false }))
    const router = createAppRouter(createMemoryHistory())

    await router.push('/dashboard')
    expect(router.currentRoute.value.name).toBe('setup')
    await router.push('/dashboard')
    expect(router.currentRoute.value.name).toBe('overview')
  })

  it('set-up accounts and older servers (no flag) are not sent to the guide', async () => {
    fetchMock.mockImplementation(async () => json(200, { ...me, onboarded: true }))
    const router = createAppRouter(createMemoryHistory())
    await router.push('/dashboard')
    expect(router.currentRoute.value.name).toBe('overview')
  })

  const meCalls = () => fetchMock.mock.calls.filter(([url]) => url === '/api/me').length

  it('redirects to /login with the target when /me is 401', async () => {
    fetchMock.mockImplementation(async () => json(401, { error: 'unauthorized', message: 'x' }))
    const router = createAppRouter(createMemoryHistory())

    await router.push('/dashboard/wallets?x=1')

    expect(router.currentRoute.value.name).toBe('login')
    expect(router.currentRoute.value.query.redirect).toBe('/dashboard/wallets?x=1')
  })

  it('loads the session once and reuses it on later navigations', async () => {
    fetchMock.mockImplementation(async () => json(200, me))
    const router = createAppRouter(createMemoryHistory())

    await router.push('/dashboard')
    await router.push('/dashboard/transactions')
    await router.push('/dashboard/summary')

    expect(router.currentRoute.value.name).toBe('summary')
    expect(meCalls()).toBe(1)
    expect(useSessionStore().activeGroup?.name).toBe('Pribadi')
  })

  it('keeps the user on the route when /me fails with 5xx and records the error', async () => {
    fetchMock.mockImplementation(async () => json(500, { error: 'internal', message: 'boom' }))
    const router = createAppRouter(createMemoryHistory())

    await router.push('/dashboard/wallets')

    expect(router.currentRoute.value.name).toBe('wallets')
    expect(useSessionStore().me).toBeNull()
    expect(useSessionStore().loadError).toBe('boom')
  })

  it('sends a logged-in user from /login to the redirect target', async () => {
    fetchMock.mockImplementation(async () => json(200, me))
    const router = createAppRouter(createMemoryHistory())

    await router.push('/login?redirect=/dashboard/groups')

    expect(router.currentRoute.value.name).toBe('groups')
  })

  it('shows /login to a guest', async () => {
    fetchMock.mockImplementation(async () => json(401, { error: 'unauthorized', message: 'x' }))
    const router = createAppRouter(createMemoryHistory())

    await router.push('/login')

    expect(router.currentRoute.value.name).toBe('login')
  })

  it('does not load the session for public pages', async () => {
    fetchMock.mockImplementation(async () => json(200, me))
    const router = createAppRouter(createMemoryHistory())

    await router.push('/undangan/abc')

    expect(router.currentRoute.value.name).toBe('invite')
    expect(meCalls()).toBe(0)
  })
})

describe('safeRedirect', () => {
  it('accepts only same-app paths', () => {
    expect(safeRedirect('/dashboard/wallets')).toBe('/dashboard/wallets')
    expect(safeRedirect('//evil.example')).toBe('/dashboard')
    expect(safeRedirect('https://evil.example')).toBe('/dashboard')
    expect(safeRedirect(undefined)).toBe('/dashboard')
  })
})

describe('session store', () => {
  const fetchMock = vi.fn<typeof fetch>()

  beforeEach(() => {
    setActivePinia(createPinia())
    vi.stubGlobal('fetch', fetchMock)
  })

  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  it('does not re-check /me after the server said we are a guest', async () => {
    fetchMock.mockImplementation(async () => json(401, { error: 'unauthorized', message: 'x' }))
    const session = useSessionStore()

    expect(await session.load()).toBeNull()
    expect(await session.load()).toBeNull()

    expect(fetchMock).toHaveBeenCalledTimes(1)
  })

  it('stores Me after a dev login and forgets it on logout', async () => {
    fetchMock.mockImplementation(async (url) =>
      url === '/api/auth/logout' ? new Response(null, { status: 204 }) : json(200, me),
    )
    const session = useSessionStore()

    await session.devLogin(7001, 'Budi')
    expect(session.me?.display_name).toBe('Budi')
    expect(JSON.parse(String(fetchMock.mock.calls[0][1]?.body))).toEqual({
      telegram_id: 7001,
      name: 'Budi',
      // No stored preference yet: the browser language, used only for a new account.
      language: navigator.language,
    })

    await session.logout()
    expect(session.me).toBeNull()
    expect(await session.load()).toBeNull()
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('refresh() always starts a new /me request', async () => {
    fetchMock.mockImplementation(async () => json(200, me))
    const session = useSessionStore()

    await Promise.all([session.refresh(), session.refresh()])

    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('load() de-duplicates concurrent calls', async () => {
    fetchMock.mockImplementation(async () => json(200, me))
    const session = useSessionStore()

    await Promise.all([session.load(), session.load()])

    expect(fetchMock).toHaveBeenCalledTimes(1)
  })

  it('clears cached queries when a different user logs in, not for the same user', async () => {
    const clearSpy = vi.spyOn(queryClient, 'clear')
    const session = useSessionStore()

    fetchMock.mockImplementation(async () => json(200, me))
    await session.devLogin(1, 'Budi')
    clearSpy.mockClear()

    await session.loginMagic('tok')
    expect(clearSpy).not.toHaveBeenCalled()

    fetchMock.mockImplementation(async () => json(200, { ...me, id: 2, display_name: 'Ani' }))
    await session.loginTelegram({ id: 2, first_name: 'Ani', auth_date: 1, hash: 'h' })
    expect(clearSpy).toHaveBeenCalledTimes(1)
    clearSpy.mockRestore()
  })
})
