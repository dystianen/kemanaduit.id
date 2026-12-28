import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import QuickEntryModal from '@/features/transactions/components/QuickEntryModal.vue'
import type { Category, QuickParse, Wallet } from '@/shared/api/types'

const cat = (id: number, name: string, kind: 'expense' | 'income', icon: string): Category => ({
  id,
  name,
  kind,
  icon,
  color: '#fff',
  keywords: [],
  monthly_budget: null,
})
const categories = [
  cat(1, 'Makanan', 'expense', '🍜'),
  cat(2, 'Hiburan', 'expense', '🎬'),
  cat(3, 'Gaji', 'income', '💰'),
]
const wallets: Wallet[] = [
  {
    id: 10,
    name: 'Tunai',
    kind: 'cash',
    initial_balance: 0,
    aliases: [],
    is_default: true,
    balance: 0,
    reserved: 0,
    savings_goal: null,
  },
]

const fetchMock = vi.fn<typeof fetch>()
/** Requests the component made, as `METHOD path body`. */
const calls: { method: string; path: string; body: unknown }[] = []
let parseReply: QuickParse = { items: [], skipped: [] }

function respond(input: RequestInfo | URL, init?: RequestInit): Response {
  const path = new URL(String(input), 'http://x').pathname.replace(/^\/api/, '')
  const method = init?.method ?? 'GET'
  const body = init?.body ? JSON.parse(String(init.body)) : undefined
  calls.push({ method, path, body })
  if (path.endsWith('/quick/parse')) return Response.json(parseReply)
  if (path.endsWith('/keywords')) return new Response(null, { status: 204 })
  return Response.json({ id: calls.length }, { status: 201 })
}

let w: VueWrapper | null = null
const q = <T extends Element = HTMLElement>(sel: string) => document.body.querySelector<T>(sel)

async function open() {
  w = mount(QuickEntryModal, {
    props: { open: false, gid: 5, categories, wallets, scan: false },
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]] },
  })
  await w.setProps({ open: true })
  await flushPromises()
  return w
}

async function type(text: string) {
  const el = q<HTMLTextAreaElement>('[data-test="quick-text"]')!
  el.value = text
  el.dispatchEvent(new Event('input'))
  await vi.advanceTimersByTimeAsync(300)
  await flushPromises()
}

async function pressEnter() {
  q('[data-test="quick-text"]')!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'Enter', cancelable: true }),
  )
  await flushPromises()
}

describe('QuickEntryModal', () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'Date'] })
    vi.setSystemTime(new Date('2026-12-28T10:00:00+07:00'))
    vi.stubGlobal('fetch', fetchMock)
    fetchMock.mockImplementation(async (i, init) => respond(i, init))
    calls.length = 0
    setActivePinia(createPinia())
    useSessionStore().me = {
      id: 7,
      display_name: 'Budi',
      telegram_username: null,
      telegram_linked: false,
      google_email: null,
      timezone: 'Asia/Jakarta',
      timezone_auto: false,
      period_start_day: 1,
      language: 'id',
      reminder_enabled: true,
      reminder_hour: 20,
      weekly_summary: true,
      active_group_id: 5,
      groups: [{ id: 5, name: 'G', is_personal: true, role: 'owner', member_count: 1 }],
    }
  })
  afterEach(() => {
    w?.unmount()
    w = null
    document.body.innerHTML = ''
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    vi.useRealTimers()
  })

  it('reads the text with the parser and Enter saves every item for today', async () => {
    parseReply = {
      items: [
        {
          kind: 'expense',
          amount: 18000,
          note: 'Kopi',
          category_id: 1,
          wallet_id: null,
          keyword: null,
        },
        {
          kind: 'income',
          amount: 400000,
          note: 'Freelance',
          category_id: 3,
          wallet_id: 10,
          keyword: null,
        },
      ],
      skipped: [],
    }
    const wrapper = await open()
    await type('kopi 18rb, +freelance 400k')

    expect(calls[0]).toEqual({
      method: 'POST',
      path: '/groups/5/quick/parse',
      body: { text: 'kopi 18rb, +freelance 400k' },
    })
    const preview = q('[data-test="quick-preview"]')!.textContent!
    expect(preview).toContain('Kopi')
    expect(preview).toContain('Freelance')
    expect(q('[data-test="quick-save"]')!.textContent).toContain('Simpan 2')

    await pressEnter()
    const saves = calls.filter((c) => c.path === '/groups/5/transactions')
    expect(saves.map((c) => c.body)).toEqual([
      {
        kind: 'expense',
        amount: 18000,
        category_id: 1,
        wallet_id: null,
        note: 'Kopi',
        occurred_on: '2026-12-28',
      },
      {
        kind: 'income',
        amount: 400000,
        category_id: 3,
        wallet_id: 10,
        note: 'Freelance',
        occurred_on: '2026-12-28',
      },
    ])
    expect(wrapper.emitted('close')).toHaveLength(1)
  })

  it('an unknown item waits for a category, then the word is remembered', async () => {
    parseReply = {
      items: [
        {
          kind: 'expense',
          amount: 50000,
          note: 'Zumba',
          category_id: null,
          wallet_id: null,
          keyword: 'zumba',
        },
      ],
      skipped: [],
    }
    await open()
    await type('zumba 50rb')
    expect(q<HTMLButtonElement>('[data-test="quick-save"]')!.disabled).toBe(true)

    await pressEnter()
    expect(calls.some((c) => c.path === '/groups/5/transactions')).toBe(false)

    const select = q<HTMLSelectElement>('[data-test="quick-category-0"]')!
    select.value = '2'
    select.dispatchEvent(new Event('change'))
    await flushPromises()
    expect(document.body.textContent).toContain('Ingat “zumba” sebagai Hiburan')

    await pressEnter()
    expect(calls.find((c) => c.path === '/groups/5/transactions')?.body).toMatchObject({
      category_id: 2,
      kind: 'expense',
    })
    expect(calls.find((c) => c.path.endsWith('/keywords'))).toEqual({
      method: 'POST',
      path: '/groups/5/categories/2/keywords',
      body: { keyword: 'zumba' },
    })
  })

  it('"Kemarin" dates the entries yesterday', async () => {
    parseReply = {
      items: [
        {
          kind: 'expense',
          amount: 25000,
          note: 'Makan',
          category_id: 1,
          wallet_id: null,
          keyword: null,
        },
      ],
      skipped: [],
    }
    await open()
    await type('makan 25rb')
    const yesterday = Array.from(document.body.querySelectorAll('button')).find(
      (b) => b.textContent?.trim() === 'Kemarin',
    )!
    yesterday.click()
    await flushPromises()
    await pressEnter()
    expect(calls.find((c) => c.path === '/groups/5/transactions')?.body).toMatchObject({
      occurred_on: '2026-12-27',
    })
  })

  it('the full form takes over what was read', async () => {
    parseReply = {
      items: [
        {
          kind: 'expense',
          amount: 18000,
          note: 'Kopi',
          category_id: 1,
          wallet_id: null,
          keyword: null,
        },
      ],
      skipped: [],
    }
    const wrapper = await open()
    await type('kopi 18rb')
    q<HTMLButtonElement>('[data-test="quick-full"]')!.click()
    expect(wrapper.emitted('full')?.[0]).toEqual([
      {
        kind: 'expense',
        amount: 18000,
        note: 'Kopi',
        category_id: 1,
        wallet_id: undefined,
        occurred_on: '2026-12-28',
      },
    ])
  })
})
