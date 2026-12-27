import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ProgressCard from '@/features/progress/components/ProgressCard.vue'
import { celebrations, titleKey } from '@/features/progress/lib'
import type { MemberProgress, Progress } from '@/shared/api/types'
import { json } from '../plans/helpers'

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const progress: Progress = {
  xp: 240,
  level: 2,
  level_xp: 100,
  next_level_xp: 300,
  streak: 5,
  best_streak: 9,
  today_done: false,
  day_off_used: true,
  week: [
    { day: '2026-12-21', state: 'done' },
    { day: '2026-12-22', state: 'off' },
    { day: '2026-12-23', state: 'done' },
    { day: '2026-12-24', state: 'pending' },
    { day: '2026-12-25', state: 'upcoming' },
    { day: '2026-12-26', state: 'upcoming' },
    { day: '2026-12-27', state: 'upcoming' },
  ],
}
const board: MemberProgress[] = [
  { user_id: 7, display_name: 'Budi', level: 2, streak: 5, today_done: false },
  { user_id: 8, display_name: 'Sari', level: 4, streak: 3, today_done: true },
]

describe('progress lib', () => {
  it('maps levels to titles', () => {
    expect(titleKey(1)).toBe('beginner')
    expect(titleKey(3)).toBe('noteTaker')
    expect(titleKey(21)).toBe('tycoon')
  })

  it('celebrates level-ups and crossed milestones only', () => {
    expect(celebrations(null, { level: 3, streak: 7 })).toEqual([])
    expect(celebrations({ level: 2, streak: 6 }, { level: 3, streak: 7 })).toEqual([
      { kind: 'level', level: 3 },
      { kind: 'streak', days: 7 },
    ])
    expect(celebrations({ level: 3, streak: 7 }, { level: 3, streak: 8 })).toEqual([])
  })
})

describe('ProgressCard', () => {
  beforeEach(() => {
    vi.stubGlobal('fetch', fetchMock)
    fetchMock.mockImplementation(async (u) =>
      String(u).endsWith('/me/progress') ? json(progress) : json(board),
    )
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  it('shows level, streak, the week and the group board', async () => {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
    w = mount(ProgressCard, {
      props: { gid: 1, shared: true, userId: 7 },
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()
    expect(w.find('[data-test="progress-level"]').text()).toBe('Level 2 · Pencatat')
    expect(w.text()).toContain('60 XP lagi ke level 3')
    expect(w.find('[data-test="progress-streak"]').text()).toContain('5')
    expect(w.text()).toContain('Catat hari ini biar runtutan tidak putus.')
    expect(w.text()).toContain('Jatah libur minggu ini sudah terpakai')
    expect(w.findAll('li[aria-label]').length).toBeGreaterThanOrEqual(7)
    // From the streak's first day (Monday here), two-letter days; today (Thursday) highlighted.
    expect(w.findAll('[data-test="weekday"]').map((d) => d.text())).toEqual([
      'Sn',
      'Sl',
      'Rb',
      'Km',
      'Jm',
      'Sb',
      'Mg',
    ])
    const today = w.find('li[aria-current="date"]')
    expect(today.attributes('aria-label')).toContain('belum dicatat')
    expect(today.find('[data-test="weekday"]').classes()).toContain('text-accent')
    const rows = w.findAll('[data-test="progress-board"] li')
    expect(rows).toHaveLength(2)
    expect(rows[0]!.text()).toContain('Budi (kamu)')
    expect(rows[1]!.text()).toContain('Lv 4')
  })

  it('hides the board in a personal group', async () => {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
    w = mount(ProgressCard, {
      props: { gid: 1, shared: false, userId: 7 },
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()
    expect(w.find('[data-test="progress-board"]').exists()).toBe(false)
    expect(fetchMock.mock.calls.every(([u]) => String(u).endsWith('/me/progress'))).toBe(true)
  })
})
