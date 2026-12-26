import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import AffordCard from '@/features/reports/components/AffordCard.vue'
import type { Affordability } from '@/shared/api/types'

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })
const fetchMock = vi.fn<typeof fetch>()
const Stub = defineComponent({ template: '<div />' })

const answer = (o: Partial<Affordability>): Affordability => ({
  verdict: 'yes',
  reason: 'fits',
  item: 'sepatu',
  amount: 800000,
  category: { id: 3, name: 'Belanja', icon: '🛍️' },
  balance: 10000000,
  savings_locked: 0,
  daily_spend: 100000,
  days_left: 17,
  period_end: '2026-12-31',
  expected_spend: 1700000,
  goals_reserve: 0,
  debts_due: 0,
  bills_due: 0,
  free_before: 8300000,
  free_after: 7500000,
  budget: null,
  no_history: false,
  ...o,
})

async function mountCard() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Stub },
      { path: '/g', name: 'goals', component: Stub },
    ],
  })
  const w = mount(AffordCard, { props: { gid: 1 }, global: { plugins: [router] } })
  await flushPromises()
  return w
}

async function ask(w: Awaited<ReturnType<typeof mountCard>>, item: string, price: string) {
  await w.find('[data-test="afford-item"]').setValue(item)
  const amount = w.find('[data-test="afford-amount"]')
  ;(amount.element as HTMLInputElement).value = price
  await amount.trigger('input')
  await w.find('form').trigger('submit')
  await flushPromises()
}

describe('AffordCard', () => {
  beforeEach(() => vi.stubGlobal('fetch', fetchMock))
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  it('asks the server and shows a yes with the breakdown', async () => {
    fetchMock.mockImplementation(async () => json(answer({})))
    const w = await mountCard()
    await ask(w, ' sepatu ', '800000')
    expect(String(fetchMock.mock.calls[0]?.[0])).toBe(
      '/api/groups/1/afford?amount=800000&item=sepatu',
    )
    const text = w.find('[data-test="afford-result"]').text()
    expect(text).toContain('Boleh! Masih aman.')
    expect(text).toContain('masih bisa dipakai Rp7.500.000 sampai 31 Des 2026')
    expect(text).toContain('Perkiraan pengeluaran 17 hari lagi')
    expect(text).toContain('−Rp1.700.000')
    expect(text).toContain('Rp8.300.000')
    expect(w.find('[data-test="afford-goal-link"]').exists()).toBe(false)
    expect(w.find('[data-test="afford-goals"]').exists()).toBe(false)
  })

  it('goals are shown apart and only warn, with overdue ones flagged', async () => {
    fetchMock.mockImplementation(async () =>
      json(
        answer({
          verdict: 'careful',
          reason: 'goals',
          amount: 300000,
          goals_reserve: 1000000,
          goals: [
            { name: 'Liburan', icon: '🏝️', share: 1000000, deadline: '2027-02-10', overdue: false },
            { name: 'Laptop', icon: '💻', share: 0, deadline: '2026-11-01', overdue: true },
          ],
          free_before: 1200000,
          free_after: 900000,
          goals_short: 100000,
        }),
      ),
    )
    const w = await mountCard()
    await ask(w, 'baju', '300000')
    const text = w.find('[data-test="afford-result"]').text()
    expect(text).toContain('Boleh, tapi hati-hati.')
    expect(text).toContain('setoran target tabungan periode ini jadi kurang Rp100.000')
    expect(text).toContain('Bisa dipakai sampai gajian')
    expect(text).toContain('Sisa setelah beli')
    expect(text).not.toContain('Uang longgar')
    const goals = w.findAll('[data-test="afford-goal"]')
    expect(goals).toHaveLength(2)
    expect(goals[0]?.text()).toContain('Rp1.000.000')
    expect(goals[0]?.text()).toContain('deadline 10 Feb 2027')
    expect(goals[1]?.text()).toContain('Deadline sudah lewat')
    expect(w.find('[data-test="afford-goals"]').text()).toContain('Kurang Rp100.000 kalau beli.')
  })

  it('a no points to savings goals', async () => {
    fetchMock.mockImplementation(async () =>
      json(answer({ verdict: 'no', reason: 'short', free_after: -700000, amount: 9000000 })),
    )
    const w = await mountCard()
    await ask(w, 'motor', '9000000')
    const text = w.find('[data-test="afford-result"]').text()
    expect(text).toContain('Sebaiknya tunda dulu.')
    expect(text).toContain('kurang sekitar Rp700.000')
    expect(w.find('[data-test="afford-goal-link"]').exists()).toBe(true)
  })

  it('needs a price before asking', async () => {
    const w = await mountCard()
    await w.find('form').trigger('submit')
    await flushPromises()
    expect(fetchMock).not.toHaveBeenCalled()
    expect(w.text()).toContain('Masukkan harga yang valid')
  })
})
