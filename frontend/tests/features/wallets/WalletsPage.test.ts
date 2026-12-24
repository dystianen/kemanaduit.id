import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import WalletsPage from '@/features/wallets/pages/WalletsPage.vue'
import type { Wallet } from '@/shared/api/types'

const wallets: Wallet[] = [
  {
    id: 10,
    name: 'Tunai',
    kind: 'cash',
    initial_balance: 0,
    aliases: ['cash'],
    is_default: true,
    balance: 150000,
  },
  {
    id: 11,
    name: 'BCA',
    kind: 'bank',
    initial_balance: 1000000,
    aliases: [],
    is_default: false,
    balance: 2500000,
  },
]

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const requests = () =>
  fetchMock.mock.calls.map(([url, init]) => ({
    url: String(url),
    method: init?.method ?? 'GET',
    body: init?.body ? (JSON.parse(String(init.body)) as Record<string, unknown>) : undefined,
  }))

const card = (name: string) =>
  Array.from(document.body.querySelectorAll<HTMLElement>('[data-test="wallet-card"]')).find(
    (el) => el.querySelector('h3')?.textContent?.trim() === name,
  )

async function setInput(sel: string, value: string) {
  const el = document.body.querySelector<HTMLInputElement>(sel)
  if (!el) throw new Error(`missing ${sel}`)
  el.value = value
  el.dispatchEvent(new Event('input'))
  await nextTick()
}

async function mountPage() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  w = mount(WalletsPage, {
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
}

describe('WalletsPage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().me = {
      id: 7,
      display_name: 'Budi',
      telegram_username: null,
      timezone: 'Asia/Jakarta',
      period_start_day: 1,
      language: 'id',
      reminder_enabled: true,
      reminder_hour: 20,
      weekly_summary: true,
      active_group_id: 1,
      groups: [{ id: 1, name: 'G', is_personal: true, role: 'owner', member_count: 1 }],
    }
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('shows the total balance, the Utama badge and hides delete for the default wallet', async () => {
    fetchMock.mockImplementation(async () => json(wallets))
    await mountPage()
    expect(document.body.querySelector('[data-test="wallet-total"]')?.textContent).toContain(
      'Rp2.650.000',
    )
    expect(card('Tunai')?.textContent).toContain('Utama')
    expect(card('BCA')?.textContent).not.toContain('Utama')
    expect(card('Tunai')?.querySelector('[aria-label="Hapus kantong Tunai"]')).toBeNull()
    expect(card('BCA')?.querySelector('[aria-label="Hapus kantong BCA"]')).not.toBeNull()
  })

  it('edit sends the full input with formatted balance and comma-separated aliases', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      init?.method === 'PATCH' ? json(wallets[1]) : json(wallets),
    )
    await mountPage()
    card('BCA')?.querySelector<HTMLButtonElement>('[aria-label="Ubah kantong BCA"]')?.click()
    await nextTick()
    await nextTick()
    expect(
      document.body.querySelector<HTMLInputElement>('[data-test="wallet-balance"]')?.value,
    ).toBe('1.000.000')
    await setInput('[data-test="wallet-balance"]', '-250000')
    await setInput('[data-test="wallet-aliases"]', 'BCA, m-banking, bca')
    const box = document.body.querySelector<HTMLInputElement>('[data-test="wallet-default"]')
    box?.click()
    await nextTick()
    document.body
      .querySelector<HTMLFormElement>('form[data-test="wallet-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()
    const patch = requests().find((r) => r.method === 'PATCH')
    expect(patch?.url).toBe('/api/groups/1/wallets/11')
    expect(patch?.body).toEqual({
      name: 'BCA',
      kind: 'bank',
      initial_balance: -250000,
      aliases: ['bca', 'm-banking'],
      is_default: true,
    })
  })

  it('create: a 422 from the server is shown inside the modal', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      init?.method === 'POST'
        ? json({ error: 'validation', message: 'Nama kantong sudah dipakai.' }, 422)
        : json(wallets),
    )
    await mountPage()
    Array.from(document.body.querySelectorAll('button'))
      .find((b) => b.textContent?.trim() === 'Tambah Kantong')
      ?.click()
    await nextTick()
    await nextTick()
    await setInput('[data-test="wallet-name"]', 'BCA')
    document.body
      .querySelector<HTMLFormElement>('form[data-test="wallet-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()
    expect(requests().find((r) => r.method === 'POST')?.body).toEqual({
      name: 'BCA',
      kind: 'cash',
      initial_balance: 0,
      aliases: [],
      is_default: false,
    })
    expect(document.body.querySelector('[role="dialog"]')?.textContent).toContain(
      'Nama kantong sudah dipakai.',
    )
  })

  it('the default checkbox is locked on for the current default wallet', async () => {
    fetchMock.mockImplementation(async () => json(wallets))
    await mountPage()
    card('Tunai')?.querySelector<HTMLButtonElement>('[aria-label="Ubah kantong Tunai"]')?.click()
    await nextTick()
    await nextTick()
    const box = document.body.querySelector<HTMLInputElement>('[data-test="wallet-default"]')
    expect(box?.checked).toBe(true)
    expect(box?.disabled).toBe(true)
  })
})
