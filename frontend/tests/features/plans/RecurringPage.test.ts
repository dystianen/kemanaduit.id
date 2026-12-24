import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import RecurringPage from '@/features/recurring/pages/RecurringPage.vue'
import type { Recurring } from '@/shared/api/types'
import { fill, json, me, mountPage, requests, submitForm } from './helpers'

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const item = (o: Partial<Recurring>): Recurring => ({
  id: 1,
  kind: 'expense',
  amount: 54000,
  note: 'Netflix',
  category: null,
  wallet: null,
  frequency: 'monthly',
  day: 25,
  month: null,
  next_on: '2026-12-25',
  auto_record: true,
  remind_before: 1,
  active: true,
  created_by: 7,
  created_at: '2026-12-01T00:00:00Z',
  last_recorded_on: null,
  installments: null,
  installments_before: 0,
  installments_paid: 0,
  ...o,
})
const items = [
  item({}),
  item({
    id: 2,
    kind: 'income',
    amount: 8_000_000,
    note: 'Gaji',
    next_on: '2027-01-25',
    auto_record: false,
  }),
  item({
    id: 3,
    note: 'Futsal',
    frequency: 'weekly',
    day: 1,
    amount: 60000,
    next_on: '2026-12-28',
  }),
]

function route(u: string, init?: RequestInit) {
  if (u.endsWith('/recurring') && (init?.method ?? 'GET') === 'GET') return json(items)
  if (u.includes('/categories') || u.includes('/wallets')) return json([])
  if (u.endsWith('/record')) return json({ recurring: items[0], transaction: { id: 5 } }, 201)
  return json(items[0], 201)
}

describe('RecurringPage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().setMe(me)
    vi.stubGlobal('fetch', fetchMock)
    vi.useFakeTimers({ toFake: ['Date'], now: new Date('2026-12-25T05:00:00Z') })
    fetchMock.mockImplementation(async (u, init) => route(String(u), init))
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    vi.useRealTimers()
    document.body.innerHTML = ''
  })

  it('lists items with schedule, due labels and monthly totals', async () => {
    w = await mountPage(RecurringPage)
    const rows = document.body.querySelectorAll('[data-test="recurring-row"]')
    expect(rows).toHaveLength(3)
    expect(rows[0]?.textContent).toContain('Tiap tgl 25')
    expect(rows[0]?.textContent).toContain('Jatuh tempo hari ini')
    expect(rows[2]?.textContent).toContain('Tiap Senin')
    expect(rows[2]?.textContent).toContain('3 hari lagi')
    // 54.000 + 60.000 × 52/12 = 314.000
    expect(document.body.querySelector('[data-test="recurring-out"]')?.textContent).toContain(
      'Rp314.000',
    )
    expect(document.body.querySelector('[data-test="recurring-in"]')?.textContent).toContain(
      'Rp8.000.000',
    )
  })

  it('records now and creates a new item', async () => {
    w = await mountPage(RecurringPage)
    document.body.querySelector<HTMLButtonElement>('[data-test="recurring-record"]')?.click()
    await flushPromises()
    expect(
      requests(fetchMock).some((r) => r.method === 'POST' && r.url.endsWith('/1/record')),
    ).toBe(true)

    document.body.querySelector<HTMLButtonElement>('[data-test="recurring-add"]')?.click()
    await flushPromises()
    await fill('[data-test="recurring-note"]', 'Listrik')
    await fill('[data-test="recurring-amount"]', '350000')
    await submitForm('[data-test="recurring-form"]')
    const post = requests(fetchMock).find(
      (r) => r.method === 'POST' && r.url === '/api/groups/1/recurring',
    )
    expect(post?.body).toEqual({
      kind: 'expense',
      amount: 350000,
      note: 'Listrik',
      category_id: null,
      wallet_id: null,
      frequency: 'monthly',
      next_on: '2026-12-25',
      auto_record: true,
      remind_before: 1,
      active: true,
      installments: null,
      installments_before: 0,
    })
  })

  it('creates an installment plan (reminded) and shows progress, skip and paid off', async () => {
    const plan = item({
      id: 4,
      note: 'Kredivo HP',
      amount: 500000,
      next_on: '2026-12-20',
      auto_record: false,
      installments: 12,
      installments_before: 3,
      installments_paid: 3,
    })
    const done = item({
      id: 5,
      note: 'Laptop',
      active: false,
      installments: 6,
      installments_paid: 6,
    })
    fetchMock.mockImplementation(async (u, init) =>
      String(u).endsWith('/recurring') && (init?.method ?? 'GET') === 'GET'
        ? json([plan, done])
        : route(String(u), init),
    )
    w = await mountPage(RecurringPage)
    const rows = document.body.querySelectorAll('[data-test="recurring-row"]')
    expect(rows[0]?.textContent).toContain('Telat 5 hari')
    expect(rows[0]?.textContent).toContain('Catat')
    expect(rows[0]?.querySelector('[data-test="recurring-plan-progress"]')?.textContent).toContain(
      'Cicilan 3 dari 12 sudah dibayar · sisa Rp4.500.000',
    )
    expect(rows[1]?.querySelector('[data-test="recurring-paid-off"]')).not.toBeNull()

    rows[0]?.querySelector<HTMLButtonElement>('[data-test="recurring-skip"]')?.click()
    await flushPromises()
    expect(requests(fetchMock).some((r) => r.method === 'POST' && r.url.endsWith('/4/skip'))).toBe(
      true,
    )

    document.body.querySelector<HTMLButtonElement>('[data-test="recurring-add"]')?.click()
    await flushPromises()
    await fill('[data-test="recurring-note"]', 'Motor')
    await fill('[data-test="recurring-amount"]', '1200000')
    document.body.querySelector<HTMLInputElement>('[data-test="recurring-plan"]')?.click()
    await flushPromises()
    await fill('[data-test="recurring-plan-total"]', '24')
    await fill('[data-test="recurring-plan-next"]', '4')
    await submitForm('[data-test="recurring-form"]')
    const post = requests(fetchMock).find(
      (r) => r.method === 'POST' && r.url === '/api/groups/1/recurring',
    )
    expect(post?.body).toMatchObject({
      note: 'Motor',
      auto_record: false,
      installments: 24,
      installments_before: 3,
    })
  })
})
