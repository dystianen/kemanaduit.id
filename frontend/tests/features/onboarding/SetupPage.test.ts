import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import SetupChecklistCard from '@/features/onboarding/components/SetupChecklistCard.vue'
import SetupPage from '@/features/onboarding/pages/SetupPage.vue'
import { json, me, requests } from '../plans/helpers'

const fetchMock = vi.fn<typeof fetch>()
const Stub = defineComponent({ template: '<div />' })

const wallets = [
  {
    id: 3,
    name: 'Tunai',
    kind: 'cash',
    initial_balance: 0,
    aliases: [],
    is_default: true,
    balance: 0,
    reserved: 0,
    savings_goal: null,
  },
]
const categories = [
  {
    id: 11,
    name: 'Makan',
    kind: 'expense',
    icon: '🍜',
    color: '#f00',
    keywords: [],
    monthly_budget: null,
  },
  {
    id: 12,
    name: 'Gaji',
    kind: 'income',
    icon: '💼',
    color: '#0f0',
    keywords: [],
    monthly_budget: null,
  },
]

function respond(bot: string | null, extra: Record<string, unknown> = {}) {
  return async (u: RequestInfo | URL, init?: RequestInit) => {
    const url = String(u)
    const method = init?.method ?? 'GET'
    if (url === '/api/me/onboarding') return json({ ...me, onboarded: true })
    if (url.endsWith('/config')) return json({ bot_username: bot, google_client_id: null })
    if (url.includes('/budget') && method === 'PUT')
      return json({ ...categories[0], monthly_budget: 1500000 })
    if (url.endsWith('/wallets')) return json(extra.wallets ?? wallets)
    if (url.endsWith('/categories')) return json(extra.categories ?? categories)
    if (url.endsWith('/recurring')) return json(extra.recurring ?? [])
    return json({})
  }
}

async function mountWith(component: typeof SetupPage, path = '/setup') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/setup', name: 'setup', component: Stub },
      { path: '/', name: 'overview', component: Stub },
    ],
  })
  await router.push(path)
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  const w = mount(component, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return { w, router }
}

describe('SetupPage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().setMe({ ...me, onboarded: false })
    vi.stubGlobal('fetch', fetchMock)
    localStorage.clear()
  })
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('walks through the steps, starting with Telegram when there is a bot', async () => {
    fetchMock.mockImplementation(respond('kemanaduitid_bot'))
    const { w, router } = await mountWith(SetupPage)
    const text = () => w.text()
    expect(text()).toContain('Langkah 1 dari 5')
    expect(text()).toContain('Hubungkan Telegram')
    expect(router.currentRoute.value.query.step).toBe('telegram')

    for (const [n, title] of [
      [2, 'Kapan kamu gajian?'],
      [3, 'Atur kantong'],
      [4, 'Pasang budget bulanan'],
      [5, 'Transaksi rutin'],
    ] as const) {
      await w.find('[data-test="setup-next"]').trigger('click')
      await flushPromises()
      expect(text()).toContain(`Langkah ${n} dari 5`)
      expect(text()).toContain(title)
    }
    await w.find('[data-test="setup-next"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-test="setup-finish"]').exists()).toBe(true)
    // Nothing set up yet: every item offers to do it now.
    expect(w.findAll('[data-test="setup-finish-item"]')).toHaveLength(4)
    expect(text()).toContain('Atur sekarang')

    await w.find('[data-test="setup-done"]').trigger('click')
    await flushPromises()
    expect(
      requests(fetchMock).some((r) => r.url === '/api/me/onboarding' && r.method === 'POST'),
    ).toBe(true)
    expect(useSessionStore().me?.onboarded).toBe(true)
    expect(router.currentRoute.value.name).toBe('overview')
  })

  it('without a bot the Telegram step is left out', async () => {
    fetchMock.mockImplementation(respond(null))
    const { w } = await mountWith(SetupPage)
    expect(w.text()).toContain('Langkah 1 dari 4')
    expect(w.text()).toContain('Kapan kamu gajian?')
  })

  it('skipping the guide marks it done too', async () => {
    fetchMock.mockImplementation(respond(null))
    const { w, router } = await mountWith(SetupPage)
    await w.find('[data-test="setup-skip-all"]').trigger('click')
    await flushPromises()
    expect(useSessionStore().me?.onboarded).toBe(true)
    expect(router.currentRoute.value.name).toBe('overview')
  })

  it('saves a budget when the field is left', async () => {
    fetchMock.mockImplementation(respond(null))
    const { w } = await mountWith(SetupPage, '/setup?step=budgets')
    expect(w.findAll('[data-test="setup-budget"]')).toHaveLength(1) // expense categories only
    const input = w.find('[data-test="setup-budget-11"]')
    ;(input.element as HTMLInputElement).value = '1500000'
    await input.trigger('input')
    await input.trigger('blur')
    await flushPromises()
    const put = requests(fetchMock).find((r) => r.method === 'PUT')
    expect(put?.url).toBe('/api/groups/1/categories/11/budget')
    expect(put?.body).toEqual({ amount: 1500000 })
  })
})

describe('SetupChecklistCard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.stubGlobal('fetch', fetchMock)
    localStorage.clear()
  })
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('also shows for a new account that never finished the guide', async () => {
    useSessionStore().setMe({ ...me, onboarded: false })
    fetchMock.mockImplementation(respond(null))
    const { w } = await mountWith(SetupChecklistCard as typeof SetupPage)
    expect(w.find('[data-test="setup-checklist"]').text()).toContain('0 dari 3 sudah beres')
  })

  it('lists what is left after the guide and can be hidden', async () => {
    useSessionStore().setMe({ ...me, onboarded: true, telegram_linked: true })
    fetchMock.mockImplementation(
      respond('kemanaduitid_bot', {
        categories: [{ ...categories[0], monthly_budget: 1000000 }],
      }),
    )
    const { w } = await mountWith(SetupChecklistCard as typeof SetupPage)
    const card = w.find('[data-test="setup-checklist"]')
    expect(card.exists()).toBe(true)
    expect(card.text()).toContain('2 dari 4 sudah beres')
    expect(w.find('[data-test="setup-checklist-wallets"]').attributes('href')).toBe(
      '/setup?step=wallets',
    )
    expect(w.find('[data-test="setup-checklist-recurring"]').exists()).toBe(true)
    expect(w.find('[data-test="setup-checklist-budgets"]').exists()).toBe(false)
    await w.find('[data-test="setup-checklist-hide"]').trigger('click')
    expect(w.find('[data-test="setup-checklist"]').exists()).toBe(false)
  })
})
