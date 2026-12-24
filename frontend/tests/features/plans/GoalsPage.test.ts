import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import GoalsPage from '@/features/goals/pages/GoalsPage.vue'
import type { Goal } from '@/shared/api/types'
import { clickButton, fill, json, me, mountPage, requests, submitForm } from './helpers'

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const goal = (o: Partial<Goal>): Goal => ({
  id: 1,
  name: 'Liburan',
  icon: '🏝️',
  target_amount: 1000000,
  saved_amount: 250000,
  deadline: null,
  created_at: '2026-12-01T00:00:00Z',
  ...o,
})

describe('GoalsPage', () => {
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

  it('shows the empty state', async () => {
    fetchMock.mockImplementation(async () => json([]))
    w = await mountPage(GoalsPage)
    expect(document.body.textContent).toContain('Belum ada target')
  })

  it('shows totals, progress and the monthly amount needed for a deadline', async () => {
    fetchMock.mockImplementation(async () =>
      json([
        goal({ deadline: '2027-06-24' }),
        goal({ id: 2, name: 'HP', saved_amount: 500000, target_amount: 500000 }),
      ]),
    )
    w = await mountPage(GoalsPage)
    expect(document.body.querySelector('[data-test="goals-total"]')?.textContent).toContain(
      'Rp750.000',
    )
    const cards = document.body.querySelectorAll('[data-test="goal-card"]')
    expect(cards[0].textContent).toContain('25%')
    // Rp750.000 left over ~6 months.
    expect(cards[0].querySelector('[data-test="goal-hint"]')?.textContent).toContain(
      'Sisihkan Rp125.000/bulan',
    )
    expect(cards[1].textContent).toContain('Tercapai')
  })

  it('creates a goal', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      init?.method === 'POST' ? json(goal({}), 201) : json([]),
    )
    w = await mountPage(GoalsPage)
    clickButton('Tambah Target')
    await flushPromises()
    await fill('[data-test="goal-name"]', 'Dana darurat')
    await fill('[data-test="goal-target"]', '10000000')
    await submitForm('form[data-test="goal-form"]')
    const post = requests(fetchMock).find((r) => r.method === 'POST')
    expect(post?.url).toBe('/api/groups/1/goals')
    expect(post?.body).toEqual({ name: 'Dana darurat', target_amount: 10000000, deadline: null })
  })

  it('withdraws from a goal with a negative entry', async () => {
    fetchMock.mockImplementation(async (url, init) => {
      if (init?.method === 'POST') return json(goal({ saved_amount: 150000 }), 201)
      if (String(url).endsWith('/entries')) return json([])
      return json([goal({})])
    })
    w = await mountPage(GoalsPage)
    document.body.querySelector<HTMLButtonElement>('[data-test="goal-deposit"]')?.click()
    await flushPromises()
    document.body.querySelector<HTMLButtonElement>('[data-test="option-withdraw"]')?.click()
    await fill('[data-test="goal-entry-amount"]', '100000')
    await submitForm('form[data-test="goal-entry-form"]')
    const post = requests(fetchMock).find((r) => r.method === 'POST')
    expect(post?.url).toBe('/api/groups/1/goals/1/entries')
    expect(post?.body).toEqual({ amount: -100000, note: '' })
  })
})
