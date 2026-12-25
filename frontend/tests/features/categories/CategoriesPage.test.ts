import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import CategoriesPage from '@/features/categories/pages/CategoriesPage.vue'
import type { Category } from '@/shared/api/types'

const DUP = 'Keyword "kopi" sudah digunakan di kategori "Makanan & Minuman".'

const categories: Category[] = [
  {
    id: 1,
    name: 'Makanan & Minuman',
    kind: 'expense',
    icon: '🍜',
    color: '#94a3b8',
    keywords: ['kopi', 'makan'],
    monthly_budget: null,
  },
  {
    id: 2,
    name: 'Transport',
    kind: 'expense',
    icon: '🚗',
    color: '#94a3b8',
    keywords: ['bensin'],
    monthly_budget: null,
  },
  {
    id: 3,
    name: 'Gaji',
    kind: 'income',
    icon: '💰',
    color: '#94a3b8',
    keywords: ['gaji'],
    monthly_budget: null,
  },
]

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  })

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

function requests() {
  return fetchMock.mock.calls.map(([url, init]) => ({
    url: String(url),
    method: init?.method ?? 'GET',
    body: init?.body ? (JSON.parse(String(init.body)) as Record<string, unknown>) : undefined,
  }))
}

async function mountPage() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  w = mount(CategoriesPage, {
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return w
}

const card = (name: string) =>
  Array.from(document.body.querySelectorAll<HTMLElement>('[data-test="category-card"]')).find(
    (el) => el.querySelector('h3')?.textContent?.trim() === name,
  )

async function typeKeyword(cardEl: HTMLElement, value: string) {
  const input = cardEl.querySelector<HTMLInputElement>('[data-test="keyword-input"]')
  if (!input) throw new Error('missing keyword input')
  input.value = value
  input.dispatchEvent(new Event('input'))
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
  await flushPromises()
  return input
}

describe('CategoriesPage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().me = {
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
      groups: [{ id: 1, name: 'G', is_personal: true, role: 'owner', member_count: 1 }],
    }
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('lists categories in Pengeluaran and Pemasukan sections with keyword chips', async () => {
    fetchMock.mockImplementation(async () => json(categories))
    await mountPage()
    const expense = document.body.querySelector('[data-test="section-expense"]')
    const income = document.body.querySelector('[data-test="section-income"]')
    expect(expense?.textContent).toContain('Pengeluaran')
    expect(expense?.textContent).toContain('Makanan & Minuman')
    expect(expense?.textContent).toContain('Transport')
    expect(income?.textContent).toContain('Gaji')
    expect(income?.textContent).not.toContain('Transport')
    expect(card('Makanan & Minuman')?.textContent).toContain('kopi')
  })

  it('inline keyword: a 422 duplicate message is shown under the card input and the text kept', async () => {
    fetchMock.mockImplementation(async (_url, init) =>
      init?.method === 'PATCH'
        ? json({ error: 'validation', message: DUP }, 422)
        : json(categories),
    )
    await mountPage()
    const transport = card('Transport')
    if (!transport) throw new Error('missing card')
    const input = await typeKeyword(transport, 'kopi')

    const patch = requests().find((r) => r.method === 'PATCH')
    expect(patch?.url).toBe('/api/groups/1/categories/2')
    expect(patch?.body).toEqual({
      name: 'Transport',
      kind: 'expense',
      icon: '🚗',
      color: '#94a3b8',
      keywords: ['bensin', 'kopi'],
    })
    expect(transport.textContent).toContain(DUP)
    expect(input.value).toBe('kopi')
  })

  it('removing a chip PATCHes the category without that keyword', async () => {
    fetchMock.mockImplementation(async (_url, init) =>
      init?.method === 'PATCH'
        ? json({ ...categories[0], keywords: ['makan'], monthly_budget: null })
        : json(categories),
    )
    await mountPage()
    const food = card('Makanan & Minuman')
    food?.querySelector<HTMLButtonElement>('button[aria-label="Hapus keyword kopi"]')?.click()
    await flushPromises()
    const patch = requests().find((r) => r.method === 'PATCH')
    expect(patch?.body).toMatchObject({ keywords: ['makan'] })
  })

  it('create modal: a 422 from the server is shown inside the modal', async () => {
    fetchMock.mockImplementation(async (_url, init) =>
      init?.method === 'POST' ? json({ error: 'validation', message: DUP }, 422) : json(categories),
    )
    await mountPage()
    Array.from(document.body.querySelectorAll('button'))
      .find((b) => b.textContent?.trim() === 'Tambah Kategori')
      ?.click()
    await nextTick()
    await nextTick()
    const name = document.body.querySelector<HTMLInputElement>('[data-test="category-name"]')
    const keywords = document.body.querySelector<HTMLInputElement>(
      '[data-test="category-keywords"]',
    )
    if (!name || !keywords) throw new Error('missing form fields')
    name.value = 'Jajan'
    name.dispatchEvent(new Event('input'))
    keywords.value = 'kopi, cilok'
    keywords.dispatchEvent(new Event('input'))
    document.body
      .querySelector<HTMLFormElement>('form[data-test="category-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()

    const post = requests().find((r) => r.method === 'POST')
    expect(post?.body).toMatchObject({
      name: 'Jajan',
      kind: 'expense',
      keywords: ['kopi', 'cilok'],
    })
    const dialog = document.body.querySelector('[role="dialog"]')
    expect(dialog?.textContent).toContain(DUP)
  })

  it('edit modal: setting a budget PUTs it after saving the category', async () => {
    fetchMock.mockImplementation(async (_url, init) => {
      if (init?.method === 'PATCH') return json(categories[0])
      if (init?.method === 'PUT') return json({ ...categories[0], monthly_budget: 2000000 })
      return json(categories)
    })
    await mountPage()
    card('Makanan & Minuman')
      ?.querySelector<HTMLButtonElement>('button[aria-label^="Ubah kategori"]')
      ?.click()
    await nextTick()
    await nextTick()
    const budget = document.body.querySelector<HTMLInputElement>('[data-test="category-budget"]')
    if (!budget) throw new Error('missing budget field')
    budget.value = '2000000'
    budget.dispatchEvent(new Event('input'))
    await nextTick()
    document.body
      .querySelector<HTMLFormElement>('form[data-test="category-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()

    const put = requests().find((r) => r.method === 'PUT')
    expect(put?.url).toBe('/api/groups/1/categories/1/budget')
    expect(put?.body).toEqual({ amount: 2000000 })
  })

  it('edit modal: no budget request when the budget is unchanged', async () => {
    fetchMock.mockImplementation(async (_url, init) =>
      init?.method === 'PATCH' ? json(categories[0]) : json(categories),
    )
    await mountPage()
    card('Makanan & Minuman')
      ?.querySelector<HTMLButtonElement>('button[aria-label^="Ubah kategori"]')
      ?.click()
    await nextTick()
    await nextTick()
    document.body
      .querySelector<HTMLFormElement>('form[data-test="category-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()
    expect(requests().some((r) => r.method === 'PATCH')).toBe(true)
    expect(requests().some((r) => r.method === 'PUT')).toBe(false)
  })

  it('disables the keyword input and chip × buttons while the PATCH is pending', async () => {
    let resolvePatch: (r: Response) => void = () => {}
    fetchMock.mockImplementation((_url, init) =>
      init?.method === 'PATCH'
        ? new Promise<Response>((resolve) => (resolvePatch = resolve))
        : Promise.resolve(json(categories)),
    )
    await mountPage()
    const food = card('Makanan & Minuman')
    if (!food) throw new Error('missing card')
    const input = await typeKeyword(food, 'ngopi')
    const removeButtons = () =>
      Array.from(food.querySelectorAll<HTMLButtonElement>('button[aria-label^="Hapus keyword"]'))

    expect(input.disabled).toBe(true)
    expect(removeButtons()).toHaveLength(2)
    expect(removeButtons().every((b) => b.disabled)).toBe(true)

    resolvePatch(
      json({ ...categories[0], keywords: ['kopi', 'makan', 'ngopi'], monthly_budget: null }),
    )
    await flushPromises()
    expect(input.disabled).toBe(false)
    expect(removeButtons().every((b) => !b.disabled)).toBe(true)
  })

  it('removing the last chip sends keywords [] and shows "Belum ada keyword."', async () => {
    let current = categories
    fetchMock.mockImplementation(async (_url, init) => {
      if (init?.method === 'PATCH') {
        current = categories.map((c) =>
          c.id === 3 ? { ...c, keywords: [], monthly_budget: null } : c,
        )
        return json(current[2])
      }
      return json(current)
    })
    await mountPage()
    const salary = card('Gaji')
    if (!salary) throw new Error('missing card')
    salary.querySelector<HTMLButtonElement>('button[aria-label="Hapus keyword gaji"]')?.click()
    await flushPromises()

    const patch = requests().find((r) => r.method === 'PATCH')
    expect(patch?.url).toBe('/api/groups/1/categories/3')
    expect(patch?.body).toMatchObject({ keywords: [] })
    const after = card('Gaji')
    expect(after?.textContent).toContain('Belum ada keyword.')
    // Focus returns to the keyword input once the removal finished.
    expect(document.activeElement).toBe(after?.querySelector('[data-test="keyword-input"]'))
  })
})
