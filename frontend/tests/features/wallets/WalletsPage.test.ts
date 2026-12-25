import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import WalletsPage from '@/features/wallets/pages/WalletsPage.vue'
import type { Transfer, Wallet } from '@/shared/api/types'

const wallets: Wallet[] = [
  {
    id: 10,
    name: 'Tunai',
    kind: 'cash',
    initial_balance: 0,
    aliases: ['cash'],
    is_default: true,
    balance: 150000,
    reserved: 0,
    savings_goal: null,
  },
  {
    id: 11,
    name: 'BCA',
    kind: 'bank',
    initial_balance: 1000000,
    aliases: [],
    is_default: false,
    balance: 2500000,
    reserved: 0,
    savings_goal: null,
  },
]

const transfers: Transfer[] = [
  {
    id: 5,
    from_wallet: { id: 11, name: 'BCA' },
    to_wallet: { id: 10, name: 'Tunai' },
    amount: 300000,
    fee: 2500,
    fee_tx_id: 99,
    note: 'tarik tunai',
    occurred_on: '2026-12-20',
    source: 'telegram',
    created_by: { id: 7, display_name: 'Budi' },
    created_at: '2026-12-20T03:00:00Z',
  },
]

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

/** GET answers: transfers on their own URL, wallets everywhere else. */
const list = (url: unknown, items: Transfer[] = transfers) =>
  String(url).includes('/transfers') ? json(items) : json(wallets)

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
      telegram_linked: false,
      google_email: null,
      timezone: 'Asia/Jakarta',
      timezone_auto: false,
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
    fetchMock.mockImplementation(async (u) => list(u))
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
    fetchMock.mockImplementation(async (u, init) =>
      init?.method === 'PATCH' ? json(wallets[1]) : list(u),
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
        : list(_u),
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
    fetchMock.mockImplementation(async (u) => list(u))
    await mountPage()
    card('Tunai')?.querySelector<HTMLButtonElement>('[aria-label="Ubah kantong Tunai"]')?.click()
    await nextTick()
    await nextTick()
    const box = document.body.querySelector<HTMLInputElement>('[data-test="wallet-default"]')
    expect(box?.checked).toBe(true)
    expect(box?.disabled).toBe(true)
  })

  it('lists transfers with their fee and note', async () => {
    fetchMock.mockImplementation(async (u) => list(u))
    await mountPage()
    const rows = document.body.querySelectorAll('[data-test="transfer-row"]')
    expect(rows).toHaveLength(1)
    const text = rows[0]?.textContent ?? ''
    expect(text).toContain('BCA')
    expect(text).toContain('Tunai')
    expect(text).toContain('Rp300.000')
    expect(text).toContain('biaya admin Rp2.500')
    expect(text).toContain('tarik tunai')
  })

  it('shows the empty state when there are no transfers', async () => {
    fetchMock.mockImplementation(async (u) => list(u, []))
    await mountPage()
    expect(document.body.querySelector('[data-test="transfer-empty"]')).not.toBeNull()
  })

  it('creates a transfer from the default wallet with an optional fee', async () => {
    fetchMock.mockImplementation(async (u, init) =>
      init?.method === 'POST' ? json(transfers[0], 201) : list(u),
    )
    await mountPage()
    document.body.querySelector<HTMLButtonElement>('[data-test="transfer-open"]')?.click()
    await nextTick()
    await nextTick()
    const from = document.body.querySelector<HTMLSelectElement>('[data-test="transfer-from"]')
    const to = document.body.querySelector<HTMLSelectElement>('[data-test="transfer-to"]')
    expect(from?.value).toBe('10')
    expect(to?.value).toBe('11')
    document.body.querySelector<HTMLButtonElement>('[data-test="transfer-swap"]')?.click()
    await nextTick()
    await setInput('[data-test="transfer-amount"]', '500000')
    await setInput('[data-test="transfer-fee"]', '2500')
    await setInput('[data-test="transfer-note"]', ' isi dompet ')
    document.body
      .querySelector<HTMLFormElement>('form[data-test="transfer-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()
    const post = requests().find((r) => r.method === 'POST')
    expect(post?.url).toBe('/api/groups/1/transfers')
    expect(post?.body).toMatchObject({
      from_wallet_id: 11,
      to_wallet_id: 10,
      amount: 500000,
      fee: 2500,
      note: 'isi dompet',
    })
    expect(post?.body?.occurred_on).toMatch(/^\d{4}-\d{2}-\d{2}$/)
  })

  it('refuses the same wallet on both sides without calling the server', async () => {
    fetchMock.mockImplementation(async (u) => list(u))
    await mountPage()
    document.body.querySelector<HTMLButtonElement>('[data-test="transfer-open"]')?.click()
    await nextTick()
    await nextTick()
    const to = document.body.querySelector<HTMLSelectElement>('[data-test="transfer-to"]')
    if (!to) throw new Error('missing select')
    to.value = '10'
    to.dispatchEvent(new Event('change'))
    await setInput('[data-test="transfer-amount"]', '1000')
    document.body
      .querySelector<HTMLFormElement>('form[data-test="transfer-form"]')
      ?.dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()
    expect(requests().some((r) => r.method === 'POST')).toBe(false)
    expect(document.body.querySelector('[role="dialog"]')?.textContent).toContain(
      'Kantong asal dan tujuan harus berbeda',
    )
  })

  it('deletes a transfer after confirming', async () => {
    fetchMock.mockImplementation(async (u, init) =>
      init?.method === 'DELETE' ? new Response(null, { status: 204 }) : list(u),
    )
    await mountPage()
    document.body
      .querySelector<HTMLButtonElement>('[aria-label="Hapus transfer BCA ke Tunai"]')
      ?.click()
    await nextTick()
    await nextTick()
    Array.from(document.body.querySelectorAll<HTMLButtonElement>('[role="dialog"] button'))
      .find((b) => b.textContent?.trim() === 'Hapus')
      ?.click()
    await flushPromises()
    expect(requests().find((r) => r.method === 'DELETE')?.url).toBe('/api/groups/1/transfers/5')
  })

  it('shows money set aside for goals and dedicated savings wallets', async () => {
    const linked = [
      { ...wallets[0] },
      { ...wallets[1], reserved: 1000000 },
      { ...wallets[1], id: 12, name: 'Jago', savings_goal: 'Liburan' },
    ]
    fetchMock.mockImplementation(async (u) =>
      String(u).includes('/transfers') ? json([]) : json(linked),
    )
    await mountPage()
    const bca = card('BCA')?.querySelector('[data-test="wallet-reserved"]')?.textContent ?? ''
    expect(bca).toContain('Untuk target')
    expect(bca).toContain('Rp1.000.000')
    expect(bca).toContain('Bebas dipakai')
    expect(bca).toContain('Rp1.500.000')
    expect(card('Jago')?.querySelector('[data-test="wallet-savings"]')?.textContent).toContain(
      'Tabungan: Liburan',
    )
    expect(card('Tunai')?.querySelector('[data-test="wallet-reserved"]')).toBeNull()
  })
})
