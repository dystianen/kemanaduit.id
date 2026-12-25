import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory } from 'vue-router'
import { createAppRouter } from '@/app/router'
import { installUnauthorizedHandler } from '@/app/unauthorized'
import { useSessionStore } from '@/features/auth/store'
import { api, setUnauthorizedHandler } from '@/shared/api/client'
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

describe('401 handler wiring', () => {
  const fetchMock = vi.fn<typeof fetch>()

  beforeEach(() => {
    vi.stubGlobal('fetch', fetchMock)
    vi.stubGlobal('scrollTo', () => {})
  })

  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    setUnauthorizedHandler(null)
  })

  async function setup(start: string) {
    const pinia = createPinia()
    setActivePinia(pinia)
    const router = createAppRouter(createMemoryHistory())
    installUnauthorizedHandler(router, pinia)
    fetchMock.mockImplementation(async () => json(200, me))
    await router.push(start)
    return { router, session: useSessionStore() }
  }

  it('on a protected route: clears the session and redirects to login with the current path', async () => {
    const { router, session } = await setup('/dashboard/wallets?x=1')
    expect(session.me).not.toBeNull()

    fetchMock.mockImplementation(async () => json(401, { error: 'unauthorized', message: 'x' }))
    await api('GET', '/groups/10/wallets').catch(() => undefined)
    await vi.waitFor(() => expect(router.currentRoute.value.name).toBe('login'))

    expect(session.me).toBeNull()
    expect(router.currentRoute.value.query.redirect).toBe('/dashboard/wallets?x=1')
  })

  it('on a public route: clears the session but stays put', async () => {
    const { router, session } = await setup('/undangan/abc')

    fetchMock.mockImplementation(async () => json(401, { error: 'unauthorized', message: 'x' }))
    await api('POST', '/invites/abc/accept').catch(() => undefined)
    await new Promise((r) => setTimeout(r, 0))

    expect(session.me).toBeNull()
    expect(router.currentRoute.value.name).toBe('invite')
  })
})
