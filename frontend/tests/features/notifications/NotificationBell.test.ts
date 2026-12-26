import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import NotificationBell from '@/features/notifications/components/NotificationBell.vue'
import type { AppNotification } from '@/shared/api/types'
import { json, me, requests } from '../plans/helpers'

const fetchMock = vi.fn<typeof fetch>()
const Stub = defineComponent({ template: '<div />' })

const base = {
  limit: null,
  days: null,
  direction: null,
  tx_kind: null,
  auto: null,
  read: false,
  urgent: false,
} as const
const items: AppNotification[] = [
  {
    ...base,
    key: 'debt:1:2026-12-14',
    kind: 'debt',
    urgent: true,
    icon: '💸',
    name: 'Citra',
    amount: 50000,
    days: -1,
    direction: 'borrowed',
  },
  {
    ...base,
    key: 'budget:2:2026-12-01:80',
    kind: 'budget_warn',
    icon: '🍜',
    name: 'Makan',
    amount: 850000,
    limit: 1000000,
  },
  {
    ...base,
    key: 'recurring:3:2026-12-16',
    kind: 'recurring',
    icon: '📺',
    name: 'Netflix',
    amount: 54000,
    days: 1,
    tx_kind: 'expense',
    auto: false,
    read: true,
  },
]

async function mountBell(feed: { items: AppNotification[]; unread: number }) {
  fetchMock.mockImplementation(async (u, init) => {
    const url = String(u)
    if (url === '/api/notifications/read') return json(null, 204)
    if (url.endsWith('/notifications') && (init?.method ?? 'GET') === 'GET') return json(feed)
    return json({})
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'overview', component: Stub },
      { path: '/debts', name: 'debts', component: Stub },
      { path: '/summary', name: 'summary', component: Stub },
      { path: '/recurring', name: 'recurring', component: Stub },
      { path: '/goals', name: 'goals', component: Stub },
    ],
  })
  await router.push('/')
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  const w = mount(NotificationBell, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return { w, router }
}

describe('NotificationBell', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().setMe(me)
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('shows the unread count and lists what needs attention', async () => {
    const { w } = await mountBell({ items, unread: 2 })
    expect(w.find('[data-test="bell-badge"]').text()).toBe('2')
    expect(w.find('[data-test="bell"]').attributes('aria-label')).toBe('Notifikasi, 2 baru')

    await w.find('[data-test="bell"]').trigger('click')
    await flushPromises()
    const text = w.find('[data-test="bell-panel"]').text()
    expect(text).toContain('Bayar hutang ke Citra')
    expect(text).toContain('Sisa Rp50.000 · telat 1 hari')
    expect(text).toContain('Budget Makan sudah 85%')
    expect(text).toContain('Terpakai Rp850.000 dari Rp1.000.000')
    expect(text).toContain('Netflix')
    expect(text).toContain('Rp54.000 · jatuh tempo besok')
    // The two new ones keep their dot while open; opening marks them read.
    expect(w.findAll('[data-test="bell-new"]')).toHaveLength(2)
    expect(w.find('[data-test="bell-badge"]').exists()).toBe(false)
    const read = requests(fetchMock).find((r) => r.url === '/api/notifications/read')
    expect(read?.method).toBe('POST')
    expect(read?.body).toEqual({ keys: ['debt:1:2026-12-14', 'budget:2:2026-12-01:80'] })
  })

  it('opens the related page and closes', async () => {
    const { w, router } = await mountBell({ items, unread: 2 })
    await w.find('[data-test="bell"]').trigger('click')
    await flushPromises()
    await w.findAll('[data-item]')[0].trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('debts')
    expect(w.find('[data-test="bell-panel"]').exists()).toBe(false)
  })

  it('says all is clear when there is nothing', async () => {
    const { w } = await mountBell({ items: [], unread: 0 })
    expect(w.find('[data-test="bell-badge"]').exists()).toBe(false)
    await w.find('[data-test="bell"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-test="bell-empty"]').text()).toContain('Semua aman')
    expect(requests(fetchMock).some((r) => r.url === '/api/notifications/read')).toBe(false)
  })
})
