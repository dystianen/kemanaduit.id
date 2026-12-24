import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import DebtsPage from '@/features/debts/pages/DebtsPage.vue'
import type { Debt, DebtList } from '@/shared/api/types'
import { clickButton, fill, json, me, mountPage, requests, submitForm } from './helpers'

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const debt = (o: Partial<Debt>): Debt => ({
  id: 1,
  direction: 'lent',
  person: 'Andi',
  amount: 300000,
  paid_amount: 100000,
  remaining: 200000,
  settled: false,
  note: 'makan',
  due_on: '2026-12-20',
  created_at: '2026-12-01T00:00:00Z',
  payments: [{ id: 9, amount: 100000, paid_on: '2026-12-05' }],
  ...o,
})
const list: DebtList = {
  totals: { owed_to_you: 200000, you_owe: 50000 },
  items: [
    debt({}),
    debt({
      id: 2,
      direction: 'borrowed',
      person: 'Citra',
      amount: 50000,
      paid_amount: 0,
      remaining: 50000,
      note: '',
      due_on: null,
      payments: [],
    }),
    debt({ id: 3, person: 'Dodi', settled: true, remaining: 0, paid_amount: 300000 }),
  ],
}

describe('DebtsPage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().setMe(me)
    vi.stubGlobal('fetch', fetchMock)
    vi.useFakeTimers({ toFake: ['Date'], now: new Date('2026-12-24T05:00:00Z') })
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    vi.useRealTimers()
    document.body.innerHTML = ''
  })

  it('shows totals, open debts per side, overdue marks and a collapsed settled list', async () => {
    fetchMock.mockImplementation(async () => json(list))
    w = await mountPage(DebtsPage)
    expect(document.body.querySelector('[data-test="debts-owed"]')?.textContent).toContain(
      'Rp200.000',
    )
    expect(document.body.querySelector('[data-test="debts-owe"]')?.textContent).toContain(
      'Rp50.000',
    )
    const lent = document.body.querySelector('[data-test="debts-lent"]')
    expect(lent?.textContent).toContain('Andi')
    expect(lent?.textContent).toContain('Lewat jatuh tempo')
    expect(document.body.querySelector('[data-test="debts-borrowed"]')?.textContent).toContain(
      'Citra',
    )
    expect(document.body.textContent).not.toContain('Dodi')
    document.body.querySelector<HTMLButtonElement>('[data-test="debts-settled-toggle"]')?.click()
    await flushPromises()
    expect(document.body.textContent).toContain('Dodi')
  })

  it('records a borrowed debt from the section button', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      init?.method === 'POST' ? json(debt({}), 201) : json(list),
    )
    w = await mountPage(DebtsPage)
    document.body
      .querySelector('[data-test="debts-borrowed"]')
      ?.querySelector<HTMLButtonElement>('button')
      ?.click()
    await flushPromises()
    await fill('[data-test="debt-person"]', 'Budi')
    await fill('[data-test="debt-amount"]', '75000')
    await submitForm('form[data-test="debt-form"]')
    const post = requests(fetchMock).find((r) => r.method === 'POST')
    expect(post?.body).toEqual({
      direction: 'borrowed',
      person: 'Budi',
      amount: 75000,
      note: '',
      due_on: null,
    })
  })

  it('pay modal is prefilled with what is left and rejects more', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      init?.method === 'POST' ? json(debt({ remaining: 0, settled: true }), 201) : json(list),
    )
    w = await mountPage(DebtsPage)
    document.body.querySelector<HTMLButtonElement>('[data-test="debt-pay"]')?.click()
    await flushPromises()
    const input = document.body.querySelector<HTMLInputElement>('[data-test="debt-pay-amount"]')
    expect(input?.value).toBe('200.000')
    await fill('[data-test="debt-pay-amount"]', '500000')
    await submitForm('form[data-test="debt-pay-form"]')
    expect(requests(fetchMock).some((r) => r.method === 'POST')).toBe(false)
    expect(document.body.textContent).toContain('Paling banyak Rp200.000')

    await fill('[data-test="debt-pay-amount"]', '200000')
    await submitForm('form[data-test="debt-pay-form"]')
    const post = requests(fetchMock).find((r) => r.method === 'POST')
    expect(post?.url).toBe('/api/groups/1/debts/1/payments')
    expect(post?.body).toEqual({ amount: 200000 })
  })

  it('shows the empty state', async () => {
    fetchMock.mockImplementation(async () =>
      json({ totals: { owed_to_you: 0, you_owe: 0 }, items: [] }),
    )
    w = await mountPage(DebtsPage)
    expect(document.body.textContent).toContain('Belum ada hutang-piutang')
    clickButton('Catat Hutang/Piutang')
  })
})
