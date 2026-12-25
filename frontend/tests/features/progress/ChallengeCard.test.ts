import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ChallengeCard from '@/features/progress/components/ChallengeCard.vue'
import type { Challenge, ChallengeWeek } from '@/shared/api/types'
import { json } from '../plans/helpers'

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const food = { id: 3, name: 'Makanan', icon: '🍜' }
const offersWeek: ChallengeWeek = {
  week_start: '2026-12-21',
  week_end: '2026-12-27',
  current: null,
  offers: [
    { kind: 'category_cap', category: food, target: 360000, baseline: 450000, xp: 100 },
    { kind: 'no_spend', category: null, target: 2, baseline: 1, xp: 80 },
    { kind: 'record_days', category: null, target: 6, baseline: 0, xp: 70 },
  ],
  last: null,
}
const active: Challenge = {
  ...offersWeek.offers[0]!,
  id: 9,
  group_id: 1,
  week_start: '2026-12-21',
  week_end: '2026-12-27',
  current: 400000,
  status: 'active',
  over: true,
}

function mountCard() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  w = mount(ChallengeCard, {
    props: { today: '2026-12-25' },
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

describe('ChallengeCard', () => {
  beforeEach(() => vi.stubGlobal('fetch', fetchMock))
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  it('offers three challenges and picks one', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      init?.method === 'POST' ? json(active, 201) : json(offersWeek),
    )
    mountCard()
    await flushPromises()
    const buttons = w!.findAll('[data-test="challenge-offers"] button')
    expect(buttons).toHaveLength(3)
    expect(buttons[0]!.text()).toContain('Makanan maks Rp360.000')
    expect(buttons[0]!.text()).toContain('Biasanya Rp450.000 per minggu')
    expect(buttons[1]!.text()).toContain('2 hari tanpa pengeluaran')
    expect(buttons[1]!.text()).toContain('Biasanya 1 hari per minggu')
    await buttons[2]!.trigger('click')
    await flushPromises()
    const post = fetchMock.mock.calls.find(([, i]) => i?.method === 'POST')!
    expect(String(post[0])).toBe('/api/me/challenge')
    expect(JSON.parse(String(post[1]?.body))).toEqual({ option: 2 })
  })

  it('shows progress and warns when a cap is exceeded', async () => {
    fetchMock.mockImplementation(async () =>
      json({ ...offersWeek, offers: [], current: active, last: { ...active, status: 'won' } }),
    )
    mountCard()
    await flushPromises()
    expect(w!.text()).toContain('Sisa 2 hari')
    expect(w!.find('[data-test="challenge-status"]').text()).toBe(
      'Sudah Rp400.000, lewat dari batas Rp360.000',
    )
    expect(w!.text()).toContain('Minggu lalu')
    expect(w!.text()).toContain('berhasil +100 XP')
  })
})
