import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import ExportXlsxModal from '@/features/transactions/components/ExportXlsxModal.vue'
import { emptyFilters } from '@/features/transactions/filters'
import type { Category } from '@/shared/api/types'
import { useToast } from '@/shared/ui/useToast'

const categories = [
  {
    id: 3,
    name: 'Makanan & Minuman',
    kind: 'expense',
    icon: '🍜',
    color: '#fff',
    keywords: [],
    monthly_budget: null,
  },
] as unknown as Category[]

function mountModal(count: number | null = 42, lowerBound = false) {
  return mount(ExportXlsxModal, {
    attachTo: document.body,
    props: {
      open: true,
      gid: 5,
      filters: {
        ...emptyFilters(),
        kind: 'expense',
        category_id: 3,
        q: 'kopi',
        from: '2026-12-01',
        to: '2026-12-31',
      },
      today: '2026-12-24',
      startDay: 1,
      categories,
      count,
      countIsLowerBound: lowerBound,
    },
  })
}

const summary = () =>
  document.body.querySelector('[data-testid="export-summary"]')?.textContent ?? ''
const button = (label: string) =>
  Array.from(document.body.querySelectorAll('button')).find((b) => b.textContent?.trim() === label)

describe('ExportXlsxModal', () => {
  const fetchMock = vi.fn<typeof fetch>()

  afterEach(() => {
    document.body.innerHTML = ''
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
  })

  it('renders the active filter summary and the approximate count', () => {
    const w = mountModal()
    expect(document.body.textContent).toContain('Ekspor ke Excel')
    expect(summary()).toContain('1 Des 2026 – 31 Des 2026')
    expect(summary()).toContain('Hanya pengeluaran · Kategori Makanan & Minuman · Cari “kopi”')
    expect(summary()).toContain('≈42 transaksi')
    w.unmount()
  })

  it('switching the period updates the range and hides the page count', async () => {
    const w = mountModal(50, true)
    expect(summary()).toContain('Lebih dari 50 transaksi')
    button('Bulan lalu')!.click()
    await flushPromises()
    expect(summary()).toContain('1 Nov 2026 – 30 Nov 2026')
    expect(summary()).not.toContain('transaksi')
    button('Semua')!.click()
    await flushPromises()
    expect(summary()).toContain('Semua waktu')
    w.unmount()
  })

  it('downloads with the chosen period, toasts and closes', async () => {
    vi.stubGlobal('fetch', fetchMock)
    URL.createObjectURL = vi.fn(() => 'blob:x')
    URL.revokeObjectURL = vi.fn()
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {})
    fetchMock.mockResolvedValue(
      new Response(new Blob(['PK']), {
        headers: { 'Content-Disposition': 'attachment; filename="a.xlsx"' },
      }),
    )
    const w = mountModal()
    button('Bulan ini')!.click()
    await flushPromises()
    button('Unduh .xlsx')!.click()
    await flushPromises()

    expect(fetchMock.mock.calls[0][0]).toBe(
      '/api/groups/5/transactions/export?kind=expense&category_id=3&from=2026-12-01&to=2026-12-31&q=kopi',
    )
    expect(useToast().toasts.value.at(-1)?.message).toBe('File Excel diunduh.')
    expect(w.emitted('close')).toHaveLength(1)
    w.unmount()
  })

  it('shows the server message on failure and stays open', async () => {
    vi.stubGlobal('fetch', fetchMock)
    fetchMock.mockResolvedValue(
      new Response(JSON.stringify({ error: 'not_found', message: 'Data tidak ditemukan.' }), {
        status: 404,
      }),
    )
    const w = mountModal()
    button('Unduh .xlsx')!.click()
    await flushPromises()
    expect(useToast().toasts.value.at(-1)).toMatchObject({
      message: 'Data tidak ditemukan.',
      tone: 'error',
    })
    expect(w.emitted('close')).toBeUndefined()
    w.unmount()
  })
})
