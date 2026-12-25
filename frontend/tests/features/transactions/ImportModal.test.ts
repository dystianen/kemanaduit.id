import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ImportModal from '@/features/transactions/components/ImportModal.vue'
import type { ImportRow } from '@/shared/api/types'

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const preview: ImportRow[] = [
  {
    occurred_on: '2026-12-24',
    note: 'Belanja Indomaret',
    amount: 45000,
    kind: 'expense',
    category_id: null,
    duplicate: false,
  },
  {
    occurred_on: '2026-12-25',
    note: 'Refund',
    amount: 10000,
    kind: 'income',
    category_id: null,
    duplicate: true,
  },
]

async function mountModal() {
  w = mount(ImportModal, {
    attachTo: document.body,
    props: {
      open: false,
      gid: 1,
      categories: [],
      wallets: [{ id: 1, name: 'Utama', is_default: true } as never],
      today: '2026-12-25',
      scanEnabled: true,
    },
    global: { plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]] },
  })
  await w.setProps({ open: true })
  await flushPromises()
}

async function upload(name: string, text: string) {
  const input = document.body.querySelector<HTMLInputElement>('[data-test="import-file"]')!
  const file = new File([text], name, { type: 'text/csv' })
  Object.defineProperty(input, 'files', { value: [file], configurable: true })
  input.dispatchEvent(new Event('change'))
  await flushPromises()
  await new Promise((r) => setTimeout(r, 0))
  await flushPromises()
}

describe('ImportModal', () => {
  beforeEach(() => vi.stubGlobal('fetch', fetchMock))
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('reads a CSV, previews with duplicates unticked and imports the ticked rows', async () => {
    fetchMock.mockImplementation(async (u) =>
      String(u).endsWith('/import/prepare') ? json({ rows: preview }) : json({ created: 1 }, 201),
    )
    await mountModal()
    await upload(
      'mutasi.csv',
      'Tanggal;Keterangan;Debit;Kredit\n24/12/2026;Belanja Indomaret;45.000;\n25/12/2026;Refund;;10.000\n',
    )
    const prep = fetchMock.mock.calls[0]!
    expect(String(prep[0])).toBe('/api/groups/1/import/prepare')
    expect(JSON.parse(String(prep[1]?.body))).toEqual({
      rows: [
        { date: '2026-12-24', description: 'Belanja Indomaret', amount: -45000 },
        { date: '2026-12-25', description: 'Refund', amount: 10000 },
      ],
    })
    const rows = document.body.querySelectorAll('[data-test="import-row"]')
    expect(rows).toHaveLength(2)
    expect(rows[1]?.textContent).toContain('mungkin duplikat')
    document.body.querySelector<HTMLButtonElement>('[data-test="import-commit"]')!.click()
    await flushPromises()
    const commit = fetchMock.mock.calls[1]!
    expect(String(commit[0])).toBe('/api/groups/1/import')
    expect(JSON.parse(String(commit[1]?.body))).toEqual({
      wallet_id: null,
      items: [
        {
          occurred_on: '2026-12-24',
          note: 'Belanja Indomaret',
          amount: 45000,
          kind: 'expense',
          category_id: null,
        },
      ],
    })
    expect(w?.emitted('close')).toBeTruthy()
  })

  it('shows a clear loading state while the AI reads a PDF', async () => {
    let finish: (r: Response) => void = () => {}
    fetchMock.mockImplementation(() => new Promise<Response>((resolve) => (finish = resolve)))
    await mountModal()
    const input = document.body.querySelector<HTMLInputElement>('[data-test="import-file"]')!
    const file = new File(['%PDF'], 'mutasi.pdf', { type: 'application/pdf' })
    Object.defineProperty(input, 'files', { value: [file], configurable: true })
    input.dispatchEvent(new Event('change'))
    await new Promise((r) => setTimeout(r, 20))
    await flushPromises()
    const box = document.body.querySelector('[data-test="import-reading"]')
    expect(box?.getAttribute('role')).toBe('status')
    expect(box?.textContent).toContain('Mengunggah file…')
    expect(box?.textContent).toContain('jangan tutup jendela ini')
    finish(json({ rows: preview }))
    await flushPromises()
    await new Promise((r) => setTimeout(r, 0))
    await flushPromises()
    expect(document.body.querySelector('[data-test="import-reading"]')).toBeNull()
    expect(document.body.querySelectorAll('[data-test="import-row"]')).toHaveLength(2)
  })

  it('asks for columns when they cannot be detected', async () => {
    await mountModal()
    await upload('x.csv', 'a,b,c\n24/12/2026,kopi,-20000\n')
    expect(fetchMock).not.toHaveBeenCalled()
    expect(document.body.querySelector('[data-test="import-apply"]')).not.toBeNull()
  })
})
