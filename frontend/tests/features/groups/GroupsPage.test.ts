import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, nextTick } from 'vue'
import { createMemoryHistory, createRouter, type Router } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import { useToast } from '@/shared/ui/useToast'
import GroupsPage from '@/features/groups/pages/GroupsPage.vue'
import type { GroupSummary, Invite, Me, Member } from '@/shared/api/types'

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const personal: GroupSummary = {
  id: 1,
  name: 'Personal',
  is_personal: true,
  role: 'owner',
  member_count: 1,
}
const group = (role: 'owner' | 'member'): GroupSummary => ({
  id: 5,
  name: 'Keluarga',
  is_personal: false,
  role,
  member_count: 2,
})
const members: Member[] = [
  {
    user_id: 7,
    display_name: 'Ani',
    telegram_username: 'ani',
    role: 'owner',
    joined_at: '2026-12-01T00:00:00Z',
  },
  {
    user_id: 8,
    display_name: 'Budi',
    telegram_username: null,
    role: 'member',
    joined_at: '2026-12-02T00:00:00Z',
  },
]
const invite: Invite = {
  token: 'abc',
  url: 'http://localhost:5173/undangan/abc',
  label: 'Budi',
  expires_at: '2026-12-31T00:00:00Z',
}

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null
let router: Router

const text = () => document.body.textContent ?? ''
const button = (label: string) =>
  Array.from(document.body.querySelectorAll('button')).find((b) => b.textContent?.trim() === label)
const requests = () =>
  fetchMock.mock.calls.map(([url, init]) => ({ url: String(url), method: init?.method ?? 'GET' }))

function setup(meId: number, role: 'owner' | 'member', activeGroupId = 5) {
  const g = group(role)
  const me: Me = {
    id: meId,
    display_name: meId === 7 ? 'Ani' : 'Budi',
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
    active_group_id: activeGroupId,
    groups: [personal, g],
  }
  useSessionStore().setMe(me)
  fetchMock.mockImplementation(async (url, init) => {
    const u = String(url)
    const m = init?.method ?? 'GET'
    if (m === 'DELETE') return new Response(null, { status: 204 })
    if (m === 'PATCH' && u === '/api/groups/5')
      return json({ error: 'validation', message: 'Nama grup sudah dipakai.' }, 422)
    if (u === '/api/groups') return json([personal, g])
    if (u === '/api/groups/5/members') return json(members)
    if (u === '/api/groups/5/invites') return json([invite])
    if (u === '/api/me') return json({ ...me, active_group_id: 1, groups: [personal] })
    return json({ error: 'not_found', message: 'x' }, 404)
  })
}

async function mountPage(path = '/dashboard/groups?group=5') {
  const Stub = defineComponent({ template: '<div />' })
  router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/dashboard/groups', component: GroupsPage },
      { path: '/dashboard', component: Stub },
    ],
  })
  await router.push(path)
  await router.isReady()
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  w = mount(GroupsPage, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
}

describe('GroupsPage', () => {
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

  it('owner: badges, Keluarkan only for others, invite links with share URL', async () => {
    setup(7, 'owner')
    await mountPage()
    const items = document.body.querySelectorAll('[data-test="group-item"]')
    expect(items[0]?.textContent).toContain('Pribadi')
    expect(items[1]?.textContent).toContain('Pemilik')
    expect(text()).not.toMatch(/\b(Owner|Member)\b/)
    expect(items[1]?.textContent).toContain('2 anggota')
    expect(document.body.querySelector('[aria-label="Keluarkan Budi"]')).not.toBeNull()
    expect(document.body.querySelector('[aria-label="Keluarkan Ani"]')).toBeNull()
    expect(button('Keluar dari grup')).toBeUndefined()
    expect(text()).toContain('Link Undangan')
    expect(text()).toContain('siapa pun yang memakainya lebih dulu menjadi anggota')
    const share = Array.from(document.body.querySelectorAll('a')).find((a) =>
      a.textContent?.includes('Bagikan ke Telegram'),
    )
    expect(share?.getAttribute('href')).toBe(
      'https://t.me/share/url?url=http%3A%2F%2Flocalhost%3A5173%2Fundangan%2Fabc&text=Gabung%20ke%20grup%20Kemanaduit%20kita',
    )
  })

  it('Personal group: no invite section and no leave button', async () => {
    setup(7, 'owner')
    await mountPage('/dashboard/groups?group=1')
    expect(text()).not.toContain('Link Undangan')
    expect(button('Keluar dari grup')).toBeUndefined()
    expect(requests().some((r) => r.url.includes('/groups/1/invites'))).toBe(false)
  })

  it('member: can leave, which deletes own membership and goes to the dashboard', async () => {
    setup(8, 'member')
    await mountPage()
    expect(text()).not.toContain('Link Undangan')
    expect(document.body.querySelector('[aria-label^="Keluarkan"]')).toBeNull()
    button('Keluar dari grup')?.click()
    await nextTick()
    await nextTick()
    button('Keluar')?.click()
    await flushPromises()
    expect(requests()).toContainEqual({ url: '/api/groups/5/members/8', method: 'DELETE' })
    // The left group is no longer readable: its members are not fetched again (would 404).
    const del = requests().findIndex((r) => r.method === 'DELETE')
    expect(
      requests()
        .slice(del)
        .some((r) => r.url === '/api/groups/5/members'),
    ).toBe(false)
    expect(useSessionStore().activeGroup?.id).toBe(1)
    expect(router.currentRoute.value.path).toBe('/dashboard')
  })

  it('copy writes the invite URL to the clipboard', async () => {
    setup(7, 'owner')
    const writeText = vi.fn(async () => {})
    vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } })
    await mountPage()
    button('Salin')?.click()
    await flushPromises()
    expect(writeText).toHaveBeenCalledWith(invite.url)
  })

  it('member leaving a group that is not active stays on the Groups page', async () => {
    setup(8, 'member', 1)
    await mountPage()
    button('Keluar dari grup')?.click()
    await nextTick()
    await nextTick()
    button('Keluar')?.click()
    await flushPromises()
    expect(requests()).toContainEqual({ url: '/api/groups/5/members/8', method: 'DELETE' })
    expect(router.currentRoute.value.path).toBe('/dashboard/groups')
    expect(router.currentRoute.value.query.group).toBeUndefined()
  })

  it('owner: Keluarkan asks for confirmation, then removes the member', async () => {
    setup(7, 'owner')
    await mountPage()
    document.body.querySelector<HTMLButtonElement>('[aria-label="Keluarkan Budi"]')?.click()
    await nextTick()
    await nextTick()
    const dialog = document.body.querySelector('[role="dialog"]')
    expect(dialog?.textContent).toContain('Keluarkan Budi?')
    expect(requests().some((r) => r.method === 'DELETE')).toBe(false)
    Array.from(dialog?.querySelectorAll('button') ?? [])
      .find((b) => b.textContent?.trim() === 'Keluarkan')
      ?.click()
    await flushPromises()
    expect(requests()).toContainEqual({ url: '/api/groups/5/members/8', method: 'DELETE' })
    expect(useToast().toasts.value.map((t) => t.message)).toContain('Budi dikeluarkan dari grup.')
    expect(router.currentRoute.value.path).toBe('/dashboard/groups')
  })

  it('rename: a 422 from the server is shown inside the modal', async () => {
    setup(7, 'owner')
    await mountPage()
    button('Ganti nama')?.click()
    await nextTick()
    await nextTick()
    const input = document.body.querySelector<HTMLInputElement>('[data-test="group-name"]')
    expect(input?.value).toBe('Keluarga')
    if (input) {
      input.value = 'Rumah'
      input.dispatchEvent(new Event('input'))
    }
    await nextTick()
    document.body
      .querySelector<HTMLFormElement>('form[data-test="group-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()
    const patch = fetchMock.mock.calls.find(([, init]) => init?.method === 'PATCH')
    expect(JSON.parse(String(patch?.[1]?.body))).toEqual({ name: 'Rumah' })
    expect(document.body.querySelector('[role="dialog"] [role="alert"]')?.textContent).toContain(
      'Nama grup sudah dipakai.',
    )
  })

  it('copy falls back to selecting the URL when the clipboard is unavailable', async () => {
    setup(7, 'owner')
    const writeText = vi.fn(async () => {
      throw new Error('denied')
    })
    vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } })
    await mountPage()
    button('Salin')?.click()
    await flushPromises()
    const input = document.body.querySelector<HTMLInputElement>('[data-test="invite-url"]')
    expect(document.activeElement).toBe(input)
    expect(input?.selectionStart).toBe(0)
    expect(input?.selectionEnd).toBe(invite.url.length)
    expect(useToast().toasts.value.map((t) => t.message)).toContain(
      'Tekan Ctrl+C / ⌘C untuk menyalin link.',
    )
  })

  describe('delete group', () => {
    const openDelete = async () => {
      button('Hapus grup')?.click()
      await nextTick()
      await nextTick()
      return document.body.querySelector('[role="dialog"]')
    }
    const type = async (value: string) => {
      const input = document.body.querySelector<HTMLInputElement>(
        '[data-test="delete-group-confirm"]',
      )
      if (input) {
        input.value = value
        input.dispatchEvent(new Event('input'))
      }
      await nextTick()
    }
    const confirmBtn = () =>
      Array.from(document.body.querySelectorAll<HTMLButtonElement>('[role="dialog"] button')).find(
        (b) => b.textContent?.trim() === 'Hapus permanen',
      )

    it('shows only to the owner of a shared group', async () => {
      setup(7, 'owner')
      await mountPage('/dashboard/groups?group=1')
      expect(button('Hapus grup')).toBeUndefined()
      await router.push('/dashboard/groups?group=5')
      await flushPromises()
      expect(button('Hapus grup')).toBeDefined()
      w?.unmount()
      w = null
      document.body.innerHTML = ''
      setup(8, 'member')
      await mountPage()
      expect(button('Hapus grup')).toBeUndefined()
    })

    it('renders Indonesian text and keeps confirm disabled until the exact name', async () => {
      setup(7, 'owner')
      await mountPage()
      const dialog = await openDelete()
      expect(dialog?.textContent).toContain('Hapus grup Keluarga?')
      expect(dialog?.textContent).toContain(
        'Grup ini beserta semua transaksi, kantong, kategori, dan anggotanya akan dihapus permanen. Tindakan ini tidak bisa dibatalkan.',
      )
      expect(dialog?.textContent).toContain(
        'Butuh arsip? Ekspor transaksinya ke Excel dulu dari halaman Transaksi.',
      )
      expect(dialog?.textContent).toContain('Ketik nama grup untuk konfirmasi')
      expect(confirmBtn()?.disabled).toBe(true)
      await type('keluarga')
      expect(confirmBtn()?.disabled).toBe(true)
      await type('Keluarga!')
      expect(confirmBtn()?.disabled).toBe(true)
      await type('  Keluarga ')
      expect(confirmBtn()?.disabled).toBe(false)
    })

    it('deletes, refreshes the session, clears ?group and goes to the dashboard', async () => {
      setup(7, 'owner')
      await mountPage()
      await openDelete()
      await type('Keluarga')
      confirmBtn()?.click()
      await flushPromises()
      expect(requests()).toContainEqual({ url: '/api/groups/5', method: 'DELETE' })
      expect(requests()).toContainEqual({ url: '/api/me', method: 'GET' })
      expect(useToast().toasts.value.map((t) => t.message)).toContain('Grup Keluarga dihapus.')
      expect(useSessionStore().activeGroup?.id).toBe(1)
      expect(router.currentRoute.value.path).toBe('/dashboard')
      expect(router.currentRoute.value.query.group).toBeUndefined()
    })

    it('shows the server error inside the modal', async () => {
      setup(7, 'owner')
      const base = fetchMock.getMockImplementation()!
      fetchMock.mockImplementation(async (url, init) =>
        init?.method === 'DELETE'
          ? json({ error: 'forbidden', message: 'Kamu tidak punya izin.' }, 403)
          : base(url, init),
      )
      await mountPage()
      await openDelete()
      await type('Keluarga')
      confirmBtn()?.click()
      await flushPromises()
      expect(document.body.querySelector('[role="dialog"] [role="alert"]')?.textContent).toContain(
        'Kamu tidak punya izin.',
      )
      expect(router.currentRoute.value.query.group).toBe('5')
    })
  })
})
