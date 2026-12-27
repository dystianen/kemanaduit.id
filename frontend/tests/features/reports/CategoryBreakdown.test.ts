import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import CategoryBreakdown from '@/features/reports/components/CategoryBreakdown.vue'
import type { CategoryTotal } from '@/shared/api/types'

const Stub = defineComponent({ template: '<div />' })
const items: CategoryTotal[] = [
  { category_id: 4, name: 'Household', icon: '🏠', color: '#0ff', total: 1_000_000 },
  { category_id: null, name: 'Tanpa kategori', icon: '❔', color: '#999', total: 50_000 },
]

async function mountWith(range?: { from: string; to: string }) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'summary', component: Stub },
      { path: '/transactions', name: 'transactions', component: Stub },
    ],
  })
  await router.push('/')
  const w = mount(CategoryBreakdown, {
    props: { items, colors: ['#0ff', '#999'], showAllocation: true, tone: 'expense', range },
    global: { plugins: [router] },
  })
  return { w, router }
}

describe('CategoryBreakdown', () => {
  it("opens a category's transactions for the period, filtered", async () => {
    const { w, router } = await mountWith({ from: '2026-12-01', to: '2026-12-31' })
    const links = w.findAll('[data-test="category-link"]')
    // Uncategorized has no filter to land on.
    expect(links).toHaveLength(1)
    expect(links[0]!.attributes('href')).toBe(
      '/transactions?kind=expense&category=4&from=2026-12-01&to=2026-12-31',
    )
    expect(links[0]!.attributes('aria-label')).toBe('Lihat transaksi Household')
    await links[0]!.trigger('click')
    await router.isReady()
    await new Promise((r) => setTimeout(r))
    expect(router.currentRoute.value.query).toEqual({
      kind: 'expense',
      category: '4',
      from: '2026-12-01',
      to: '2026-12-31',
    })
  })

  it('is a plain list without a period', async () => {
    const { w } = await mountWith()
    expect(w.findAll('[data-test="category-link"]')).toHaveLength(0)
  })
})
