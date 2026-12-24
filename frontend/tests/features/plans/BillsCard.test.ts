import { VueQueryPlugin, QueryClient } from '@tanstack/vue-query'
import { flushPromises, mount, RouterLinkStub, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import BillsCard from '@/features/recurring/components/BillsCard.vue'
import { billsFor } from '@/features/recurring/lib'
import type { Recurring } from '@/shared/api/types'
import { json, requests } from './helpers'

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const item = (o: Partial<Recurring>): Recurring => ({
  id: 1,
  kind: 'expense',
  amount: 500000,
  note: 'Kredivo',
  category: null,
  wallet: null,
  frequency: 'monthly',
  day: 5,
  month: null,
  next_on: '2026-12-05',
  auto_record: false,
  remind_before: 1,
  active: true,
  created_by: 7,
  created_at: '2026-11-01T00:00:00Z',
  last_recorded_on: null,
  installments: 12,
  installments_before: 3,
  installments_paid: 3,
  ...o,
})
const items = [
  item({}),
  item({ id: 2, note: 'Listrik', next_on: '2026-12-27', installments: null, installments_paid: 0 }),
  item({
    id: 3,
    note: 'Netflix',
    next_on: '2027-01-10',
    auto_record: true,
    last_recorded_on: '2026-12-10',
    installments: null,
  }),
  item({ id: 4, kind: 'income', note: 'Gaji', next_on: '2026-12-25', installments: null }),
  item({ id: 5, note: 'Gym', next_on: '2026-12-30', auto_record: true, installments: null }),
]

describe('billsFor', () => {
  it('lists unpaid bills (overdue first) then the ones paid this period, no income', () => {
    const b = billsFor(items, '2026-12-25', '2026-12-01', '2026-12-31')
    expect(b.map((x) => [x.item.note, x.status, x.days])).toEqual([
      ['Kredivo', 'overdue', -20],
      ['Listrik', 'due', 2],
      ['Gym', 'upcoming', 5],
      ['Netflix', 'paid', 0],
    ])
  })
})

describe('BillsCard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.stubGlobal('fetch', fetchMock)
    fetchMock.mockImplementation(async (_u, init) =>
      (init?.method ?? 'GET') === 'GET'
        ? json(items)
        : json({ recurring: items[0], transaction: { id: 9 } }, 201),
    )
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('shows what is left to pay and pays with one tap', async () => {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
    w = mount(BillsCard, {
      props: { gid: 1, range: { from: '2026-12-01', to: '2026-12-31' }, today: '2026-12-25' },
      attachTo: document.body,
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
        stubs: { RouterLink: RouterLinkStub },
      },
    })
    await flushPromises()
    const summary = w.find('[data-test="bills-summary"]').text()
    expect(summary).toContain('Rp1.500.000 belum dibayar')
    expect(summary).toContain('1 telat')
    expect(summary).toContain('1 sudah dibayar')
    const rows = w.findAll('[data-test="bill-row"]')
    expect(rows).toHaveLength(4)
    expect(rows[0]!.text()).toContain('Telat 20 hari')
    expect(rows[0]!.text()).toContain('cicilan 4/12')
    // Automatic ones have no pay button.
    expect(rows[2]!.find('[data-test="bill-pay"]').exists()).toBe(false)
    expect(rows[3]!.find('[data-test="bill-paid"]').exists()).toBe(true)

    await rows[0]!.find('[data-test="bill-pay"]').trigger('click')
    await flushPromises()
    expect(
      requests(fetchMock).some((r) => r.method === 'POST' && r.url.endsWith('/recurring/1/record')),
    ).toBe(true)
  })
})
