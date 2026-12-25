import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import InvitePage from '@/features/groups/pages/InvitePage.vue'
import type { GroupSummary, InvitePreview, Me } from '@/shared/api/types'

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const personal: GroupSummary = {
  id: 1,
  name: 'Personal',
  is_personal: true,
  role: 'owner',
  member_count: 1,
}
const keluarga: GroupSummary = {
  id: 5,
  name: 'Keluarga',
  is_personal: false,
  role: 'member',
  member_count: 2,
}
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
  groups: [personal],
}

const preview = (status: InvitePreview['status']): InvitePreview => ({
  group_name: 'Keluarga',
  inviter_name: 'Ani',
  status,
})

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null
let router: Router

const buttons = () => Array.from(document.body.querySelectorAll('button'))
const joinButton = () => buttons().find((b) => b.textContent?.trim() === 'Gabung')
const requests = () =>
  fetchMock.mock.calls.map(([url, init]) => ({
    url: String(url),
    method: init?.method ?? 'GET',
    body: init?.body ? String(init.body) : undefined,
  }))

async function mountPage(token = 'tok123') {
  const Stub = defineComponent({ template: '<div />' })
  router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/undangan/:token', name: 'invite', component: InvitePage },
      { path: '/dashboard', name: 'overview', component: Stub },
      { path: '/login', name: 'login', component: Stub },
    ],
  })
  await router.push(`/undangan/${token}`)
  await router.isReady()
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  w = mount(InvitePage, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
}

describe('InvitePage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('a used invite shows the invalid message and no Gabung button', async () => {
    useSessionStore().setMe(me)
    fetchMock.mockImplementation(async () => json(preview('used')))
    await mountPage()
    expect(document.body.textContent).toContain('Link undangan sudah tidak berlaku.')
    expect(joinButton()).toBeUndefined()
  })

  it('an unknown token (404) shows the same invalid message', async () => {
    useSessionStore().setMe(me)
    fetchMock.mockImplementation(async () =>
      json({ error: 'not_found', message: 'Data tidak ditemukan.' }, 404),
    )
    await mountPage()
    expect(document.body.textContent).toContain('Link undangan sudah tidak berlaku.')
    expect(joinButton()).toBeUndefined()
  })

  it('a valid invite with a session shows the preview and a Gabung button', async () => {
    useSessionStore().setMe(me)
    fetchMock.mockImplementation(async () => json(preview('valid')))
    await mountPage()
    expect(document.body.textContent).toContain('Ani mengundangmu ke grup Keluarga')
    expect(joinButton()).toBeDefined()
  })

  it('a valid invite without a session asks to log in instead of Gabung', async () => {
    fetchMock.mockImplementation(async (url) =>
      String(url).endsWith('/me')
        ? json({ error: 'unauthorized', message: 'Belum masuk.' }, 401)
        : String(url).endsWith('/config')
          ? json({ bot_username: '', dev_login: false })
          : json(preview('valid')),
    )
    await mountPage()
    expect(document.body.textContent).toContain('Ani mengundangmu ke grup Keluarga')
    expect(document.body.textContent).toContain('Masuk dulu untuk bergabung')
    expect(joinButton()).toBeUndefined()
  })

  it('Gabung accepts the invite, refreshes the session and goes to the dashboard', async () => {
    useSessionStore().setMe(me)
    const joined: Me = { ...me, active_group_id: 5, groups: [personal, keluarga] }
    fetchMock.mockImplementation(async (url, init) => {
      const u = String(url)
      if (u.endsWith('/accept') && init?.method === 'POST') return json(keluarga)
      if (u.endsWith('/me')) return json(joined)
      if (u.endsWith('/groups')) return json([personal, keluarga])
      return json(preview('valid'))
    })
    await mountPage()
    joinButton()?.click()
    await flushPromises()
    const accept = requests().find((r) => r.url === '/api/invites/tok123/accept')
    expect(accept?.method).toBe('POST')
    expect(accept?.body).toBe('{}')
    expect(useSessionStore().activeGroup?.name).toBe('Keluarga')
    expect(router.currentRoute.value.path).toBe('/dashboard')
  })

  it('a 422 on accept is shown inline and the user stays on the page', async () => {
    useSessionStore().setMe(me)
    fetchMock.mockImplementation(async (url, init) =>
      String(url).endsWith('/accept') && init?.method === 'POST'
        ? json({ error: 'validation', message: 'Kamu sudah menjadi anggota grup ini.' }, 422)
        : json(preview('valid')),
    )
    await mountPage()
    joinButton()?.click()
    await flushPromises()
    expect(document.body.querySelector('[role="alert"]')?.textContent).toContain(
      'Kamu sudah menjadi anggota grup ini.',
    )
    expect(router.currentRoute.value.path).toBe('/undangan/tok123')
  })
})
