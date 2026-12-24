import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, nextTick } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import SettingsPage from '@/features/settings/pages/SettingsPage.vue'
import type { Me } from '@/shared/api/types'

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const me: Me = {
  id: 7,
  display_name: 'Budi',
  telegram_username: 'budi_tg',
  timezone: 'Asia/Jakarta',
  period_start_day: 1,
  active_group_id: 1,
  groups: [{ id: 1, name: 'Personal', is_personal: true, role: 'owner', member_count: 1 }],
}

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const el = <T extends HTMLElement>(sel: string) => {
  const e = document.body.querySelector<T>(sel)
  if (!e) throw new Error(`missing ${sel}`)
  return e
}
async function set(sel: string, value: string) {
  const input = el<HTMLInputElement | HTMLSelectElement>(sel)
  input.value = value
  input.dispatchEvent(new Event(input instanceof HTMLSelectElement ? 'change' : 'input'))
  await nextTick()
}
const submit = async () => {
  el('form[data-test="settings-form"]').dispatchEvent(new Event('submit', { cancelable: true }))
  await flushPromises()
}

async function mountPage() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: defineComponent({ template: '<div />' }) }],
  })
  await router.push('/')
  const queryClient = new QueryClient()
  w = mount(SettingsPage, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
}

describe('SettingsPage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().setMe(me)
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('shows the profile and the linked Telegram account', async () => {
    await mountPage()
    expect(el<HTMLInputElement>('[data-test="settings-name"]').value).toBe('Budi')
    expect(el<HTMLInputElement>('[data-test="settings-start-day"]').value).toBe('1')
    expect(el('[data-test="settings-telegram"]').textContent?.trim()).toBe('@budi_tg')
  })

  it('includes the Install Aplikasi card', async () => {
    await mountPage()
    expect(el('#install-heading').textContent).toBe('Install Aplikasi')
  })

  it('save PATCHes /me and puts the response in the session (period follows)', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      json({ ...me, ...(JSON.parse(String(init?.body)) as object) }),
    )
    await mountPage()
    await set('[data-test="settings-zone"]', '__other__')
    await set('[data-test="settings-zone-other"]', 'Asia/Singapore')
    await set('[data-test="settings-start-day"]', '25')
    await submit()
    const [url, init] = fetchMock.mock.calls[0] ?? []
    expect(String(url)).toBe('/api/me')
    expect(init?.method).toBe('PATCH')
    expect(JSON.parse(String(init?.body))).toEqual({
      display_name: 'Budi',
      timezone: 'Asia/Singapore',
      period_start_day: 25,
    })
    expect(useSessionStore().me?.period_start_day).toBe(25)
    expect(useSessionStore().me?.timezone).toBe('Asia/Singapore')
  })

  it('out-of-range day is rejected locally; a server 422 is shown inline', async () => {
    fetchMock.mockImplementation(async () =>
      json({ error: 'validation', message: 'Zona waktu tidak dikenal.' }, 422),
    )
    await mountPage()
    await set('[data-test="settings-start-day"]', '29')
    await submit()
    expect(fetchMock).not.toHaveBeenCalled()
    expect(document.body.textContent).toContain('Isi angka 1 sampai 28.')
    await set('[data-test="settings-start-day"]', '5')
    await submit()
    expect(document.body.querySelector('[role="alert"]')?.textContent).toContain(
      'Zona waktu tidak dikenal.',
    )
    expect(useSessionStore().me?.period_start_day).toBe(1)
  })

  it('unsaved edits survive a session update (e.g. a group switch)', async () => {
    await mountPage()
    await set('[data-test="settings-name"]', 'Budi Baru')
    await set('[data-test="settings-start-day"]', '25')
    useSessionStore().setMe({ ...me, active_group_id: 2 })
    await flushPromises()
    expect(el<HTMLInputElement>('[data-test="settings-name"]').value).toBe('Budi Baru')
    expect(el<HTMLInputElement>('[data-test="settings-start-day"]').value).toBe('25')
  })

  it('after a successful save the form shows the saved values', async () => {
    fetchMock.mockImplementation(async () => json({ ...me, display_name: 'Budi S.' }))
    await mountPage()
    await set('[data-test="settings-name"]', '  Budi S.  ')
    await submit()
    expect(el<HTMLInputElement>('[data-test="settings-name"]').value).toBe('Budi S.')
  })
})
