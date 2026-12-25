import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ChallengeCard from '@/features/progress/components/ChallengeCard.vue'
import type { Challenge, ChallengeWeek, MemberWeek } from '@/shared/api/types'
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

function mountCard(extra: Record<string, unknown> = {}) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  w = mount(ChallengeCard, {
    props: { gid: 1, today: '2026-12-25', userId: 7, ...extra },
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
    expect(String(post[0])).toBe('/api/groups/1/challenge')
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

  it('lists each family member with their challenge and a pace warning', async () => {
    const board: MemberWeek[] = [
      {
        user_id: 7,
        display_name: 'Ani',
        challenge: null,
        week_spent: 50000,
        usual_weekly: 300000,
        ahead_of_pace: false,
      },
      {
        user_id: 8,
        display_name: 'Budi',
        challenge: active,
        week_spent: 400000,
        usual_weekly: 450000,
        ahead_of_pace: true,
      },
    ]
    fetchMock.mockImplementation(async (u) =>
      String(u).endsWith('/board') ? json(board) : json(offersWeek),
    )
    mountCard({ groupName: 'Keluarga' })
    await flushPromises()
    expect(w!.text()).toContain('grup Keluarga')
    const rows = w!.findAll('[data-test="challenge-board"] li')
    expect(rows).toHaveLength(2)
    // The one needing attention comes first.
    expect(rows[0]!.text()).toContain('Budi')
    expect(rows[0]!.text()).toContain('Sudah Rp400.000, lewat dari batas Rp360.000')
    expect(rows[0]!.find('[data-test="pace-warning"]').text()).toContain(
      'Pengeluaran Budi minggu ini lebih cepat dari biasanya (biasanya Rp450.000 per minggu)',
    )
    expect(rows[1]!.text()).toContain('Ani (kamu)')
    expect(rows[1]!.text()).toContain('Belum memilih tantangan')
    expect(fetchMock.mock.calls.some(([u]) => String(u) === '/api/groups/1/challenge/board')).toBe(
      true,
    )
  })
})
