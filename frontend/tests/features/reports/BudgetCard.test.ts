import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import BudgetCard from '@/features/reports/components/BudgetCard.vue'
import type { BudgetStatus } from '@/shared/api/types'

const json = (body: unknown) =>
  new Response(JSON.stringify(body), { headers: { 'Content-Type': 'application/json' } })
const fetchMock = vi.fn<typeof fetch>()

async function mountCard(rows: BudgetStatus[]) {
  fetchMock.mockImplementation(async () => json(rows))
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: defineComponent({ template: '<div />' }) },
      { path: '/c', name: 'categories', component: defineComponent({ template: '<div />' }) },
    ],
  })
  const w = mount(BudgetCard, {
    props: { gid: 1, range: { from: '2026-12-01', to: '2026-12-31' } },
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
  await flushPromises()
  return w
}

const row = (o: Partial<BudgetStatus>): BudgetStatus => ({
  category_id: 1,
  name: 'Makan',
  icon: '🍜',
  color: '#d4f75c',
  budget: 1000000,
  spent: 0,
  ...o,
})

describe('BudgetCard', () => {
  beforeEach(() => vi.stubGlobal('fetch', fetchMock))
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  it('asks the budgets report for the given range', async () => {
    await mountCard([])
    expect(fetchMock.mock.calls[0][0]).toBe(
      '/api/groups/1/reports/budgets?from=2026-12-01&to=2026-12-31',
    )
  })

  it('shows a setup hint when there are no budgets', async () => {
    const w = await mountCard([])
    expect(w.find('[data-test="budget-empty"]').exists()).toBe(true)
  })

  it('shows progress, what is left, and caps the bar at 100%', async () => {
    const w = await mountCard([
      row({ category_id: 1, name: 'Makan', spent: 1200000 }),
      row({ category_id: 2, name: 'Jajan', spent: 850000 }),
      row({ category_id: 3, name: 'Bensin', spent: 250000 }),
    ])
    const rows = w.findAll('[data-test="budget-row"]')
    expect(rows).toHaveLength(3)
    expect(rows[0].text()).toContain('120%')
    expect(rows[0].text()).toContain('lewat Rp200.000')
    expect(rows[0].find('[role="progressbar"] > div').attributes('style')).toContain('width: 100%')
    expect(rows[1].find('[role="progressbar"] > div').classes()).toContain('bg-warn')
    expect(rows[2].text()).toContain('sisa Rp750.000')
    expect(rows[2].find('[role="progressbar"] > div').classes()).toContain('bg-accent')
  })
})
