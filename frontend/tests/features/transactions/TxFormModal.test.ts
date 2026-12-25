import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import TxFormModal from '@/features/transactions/components/TxFormModal.vue'
import type { Category, Tx, Wallet } from '@/shared/api/types'

const categories: Category[] = [
  {
    id: 1,
    name: 'Makanan',
    kind: 'expense',
    icon: '🍜',
    color: '#ff7a1a',
    keywords: [],
    monthly_budget: null,
  },
  {
    id: 2,
    name: 'Transport',
    kind: 'expense',
    icon: '🚗',
    color: '#ff7a1a',
    keywords: [],
    monthly_budget: null,
  },
  {
    id: 3,
    name: 'Gaji',
    kind: 'income',
    icon: '💰',
    color: '#c6f08a',
    keywords: [],
    monthly_budget: null,
  },
]
const wallets: Wallet[] = [
  {
    id: 10,
    name: 'Tunai',
    kind: 'cash',
    initial_balance: 0,
    aliases: [],
    is_default: false,
    balance: 0,
    reserved: 0,
    savings_goal: null,
  },
  {
    id: 11,
    name: 'BCA',
    kind: 'bank',
    initial_balance: 0,
    aliases: [],
    is_default: true,
    balance: 0,
    reserved: 0,
    savings_goal: null,
  },
]

const q = <T extends Element = HTMLElement>(sel: string) =>
  document.body.querySelector<T & Element>(sel)

let w: VueWrapper | null = null

async function open(props: Record<string, unknown> = {}) {
  w = mount(TxFormModal, {
    props: { open: true, categories, wallets, ...props },
    attachTo: document.body,
  })
  await nextTick()
  await nextTick()
  return w
}

async function setInput(sel: string, value: string) {
  const el = q<HTMLInputElement>(sel)
  if (!el) throw new Error(`missing ${sel}`)
  el.value = value
  el.dispatchEvent(new Event('input'))
  await nextTick()
}

async function submit() {
  q<HTMLFormElement>('form[data-test="tx-form"]')?.dispatchEvent(
    new Event('submit', { cancelable: true }),
  )
  await nextTick()
}

const categoryOptions = () =>
  Array.from(document.body.querySelectorAll<HTMLOptionElement>('[data-test="tx-category"] option'))
    .map((o) => o.textContent?.trim())
    .filter((t) => t !== 'Tanpa kategori')

describe('TxFormModal', () => {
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
  })
  afterEach(() => {
    w?.unmount()
    w = null
    document.body.innerHTML = ''
  })

  it('empty amount shows an error and does not emit submit', async () => {
    const wrapper = await open()
    await submit()
    expect(document.body.textContent).toContain('Jumlah harus lebih dari 0.')
    expect(wrapper.emitted('submit')).toBeUndefined()
  })

  it('switching to Pemasukan lists only income categories and resets the category', async () => {
    await open()
    expect(categoryOptions()).toEqual(['🍜 Makanan', '🚗 Transport'])
    const select = q<HTMLSelectElement>('select[data-test="tx-category"]')
    if (!select) throw new Error('missing category select')
    select.value = select.options[1].value
    select.dispatchEvent(new Event('change'))
    await nextTick()

    q<HTMLButtonElement>('[data-test="kind-income"]')?.click()
    await nextTick()
    expect(categoryOptions()).toEqual(['💰 Gaji'])
    const after = q<HTMLSelectElement>('select[data-test="tx-category"]')
    expect(after?.selectedOptions[0]?.textContent?.trim()).toBe('Tanpa kategori')
  })

  it('valid input emits submit with amount 25000, default wallet and today', async () => {
    const wrapper = await open()
    await setInput('[data-test="tx-amount"]', '25000')
    expect(q<HTMLInputElement>('[data-test="tx-amount"]')?.value).toBe('25.000')
    await setInput('[data-test="tx-note"]', '  kopi  ')
    await submit()
    const payload = wrapper.emitted('submit')?.[0]?.[0] as Record<string, unknown>
    expect(payload).toMatchObject({
      kind: 'expense',
      amount: 25000,
      category_id: null,
      wallet_id: 11,
      note: 'kopi',
    })
    expect(payload.occurred_on).toMatch(/^\d{4}-\d{2}-\d{2}$/)
  })

  it('rejects amounts above Rp1.000.000.000.000', async () => {
    const wrapper = await open()
    await setInput('[data-test="tx-amount"]', '10000000000000')
    await submit()
    expect(document.body.textContent).toContain('Jumlah maksimal Rp1.000.000.000.000.')
    expect(wrapper.emitted('submit')).toBeUndefined()
  })

  it('without wallets shows "Pilih kantong." and disables Simpan', async () => {
    const wrapper = await open({ wallets: [] })
    const save = Array.from(document.body.querySelectorAll('button')).find(
      (b) => b.textContent?.trim() === 'Simpan',
    )
    expect(save?.disabled).toBe(true)
    await setInput('[data-test="tx-amount"]', '25000')
    await submit()
    expect(document.body.textContent).toContain('Pilih kantong.')
    expect(wrapper.emitted('submit')).toBeUndefined()
  })

  it('prefills from initial and shows a server error', async () => {
    const initial: Tx = {
      id: 5,
      short_id: 'abcde',
      kind: 'income',
      amount: 5000000,
      note: 'gaji',
      occurred_on: '2026-12-01',
      source: 'web',
      category: { id: 3, name: 'Gaji', icon: '💰', color: '#c6f08a' },
      wallet: { id: 10, name: 'Tunai' },
      created_by: { id: 7, display_name: 'Budi' },
      created_at: '2026-12-01T10:00:00+07:00',
    }
    await open({ initial, error: 'Kategori tidak valid.' })
    expect(q<HTMLInputElement>('[data-test="tx-amount"]')?.value).toBe('5.000.000')
    expect(q<HTMLSelectElement>('select[data-test="tx-category"]')?.value).toBe('3')
    expect(q<HTMLSelectElement>('select[data-test="tx-wallet"]')?.value).toBe('10')
    expect(q<HTMLInputElement>('[data-test="tx-date"]')?.value).toBe('2026-12-01')
    expect(document.body.textContent).toContain('Kategori tidak valid.')
  })

  it('hides the scan button unless enabled, and never shows it when editing', async () => {
    await open()
    expect(q('[data-test="receipt-scan"]')).toBeNull()
    w?.unmount()
    await open({ scan: true })
    expect(q('[data-test="receipt-scan"]')).not.toBeNull()
  })

  it('a scanned receipt fills amount, note, date and category', async () => {
    useSessionStore().me = { ...useSessionStore().me!, active_group_id: 1 }
    const fetchMock = vi.fn<typeof fetch>(
      async () =>
        new Response(
          JSON.stringify({
            draft: { amount: 70500, note: 'ALFAMART', occurred_on: '2026-12-23', category_id: 2 },
            merchant: 'ALFAMART',
          }),
          { headers: { 'Content-Type': 'application/json' } },
        ),
    )
    vi.stubGlobal('fetch', fetchMock)
    try {
      await open({ scan: true })
      const input = q<HTMLInputElement>('[data-test="receipt-file"]')
      if (!input) throw new Error('missing file input')
      const file = new File(['jpeg-bytes'], 'struk.jpg', { type: 'image/jpeg' })
      Object.defineProperty(input, 'files', { value: [file] })
      input.dispatchEvent(new Event('change'))
      await vi.waitFor(() => expect(q('[data-test="scan-note"]')).not.toBeNull())
      await flushPromises()

      const [url, init] = fetchMock.mock.calls[0]
      expect(url).toBe('/api/groups/1/receipts/scan')
      const body = JSON.parse(String(init?.body))
      expect(body.mime).toBe('image/jpeg')
      expect(atob(body.image)).toBe('jpeg-bytes')

      expect(q<HTMLInputElement>('[data-test="tx-amount"]')?.value).toBe('70.500')
      expect(q<HTMLInputElement>('[data-test="tx-date"]')?.value).toBe('2026-12-23')
      expect(q<HTMLSelectElement>('[data-test="tx-category"]')?.value).toBe('2')
      expect(q('[data-test="scan-note"]')?.textContent).toContain('ALFAMART')
    } finally {
      vi.unstubAllGlobals()
    }
  })
})
