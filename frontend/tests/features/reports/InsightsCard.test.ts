import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import InsightsCard from '@/features/reports/components/InsightsCard.vue'
import type { Insights } from '@/shared/api/types'

const fetchMock = vi.fn<typeof fetch>()
const body: Insights = {
  from: '2026-12-01',
  to: '2026-12-25',
  prev_from: '2026-11-01',
  prev_to: '2026-11-25',
  income: 5_000_000,
  expense: 2_000_000,
  items: [
    { type: 'total_change', before: 1_000_000, now: 2_000_000, pct: 100 },
    { type: 'savings', income: 5_000_000, expense: 2_000_000, pct: 60 },
    { type: 'habit', note: 'Kopi', count: 4, total: 120_000 },
    { type: 'weekend', weekend_avg: 150_000, weekday_avg: 60_000, ratio_x10: 25 },
  ],
}

describe('InsightsCard', () => {
  beforeEach(() => vi.stubGlobal('fetch', fetchMock))
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  it('asks for the range and renders each insight', async () => {
    fetchMock.mockResolvedValue(
      new Response(JSON.stringify(body), { headers: { 'Content-Type': 'application/json' } }),
    )
    const w = mount(InsightsCard, {
      props: { gid: 1, range: { from: '2026-12-01', to: '2026-12-25' } },
      global: { plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]] },
    })
    await flushPromises()
    expect(String(fetchMock.mock.calls[0]?.[0])).toBe(
      '/api/groups/1/reports/insights?from=2026-12-01&to=2026-12-25',
    )
    const items = w.findAll('[data-test="insight"]').map((i) => i.text())
    expect(items[0]).toContain('naik 100%')
    expect(items[1]).toContain('menyisakan 60%')
    expect(items[2]).toContain('"Kopi" tercatat 4 kali')
    expect(items[3]).toContain('2,5×')
    expect(w.text()).toContain('Dibanding 1 Nov')
  })
})
