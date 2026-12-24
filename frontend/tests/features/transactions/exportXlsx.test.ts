import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  buildExportQuery,
  describeFilters,
  downloadXlsx,
  exportPath,
  filenameFromDisposition,
  rangeLabel,
} from '@/features/transactions/exportXlsx'
import { emptyFilters, type TxFilters } from '@/features/transactions/filters'
import { ApiError } from '@/shared/api/client'

const TODAY = '2026-12-24'
const f = (over: Partial<TxFilters> = {}): TxFilters => ({ ...emptyFilters(), ...over })

describe('buildExportQuery', () => {
  const filters = f({
    kind: 'expense',
    category_id: 3,
    wallet_id: 4,
    created_by: 9,
    from: '2026-11-01',
    to: '2026-11-15',
    q: '  kopi ',
  })

  it('"Sesuai filter" maps every page filter, including its dates', () => {
    expect(buildExportQuery(filters, 'filter', TODAY, 1)).toEqual({
      kind: 'expense',
      category_id: 3,
      wallet_id: 4,
      created_by: 9,
      from: '2026-11-01',
      to: '2026-11-15',
      q: 'kopi',
    })
    expect(buildExportQuery(f(), 'filter', TODAY, 1)).toEqual({})
  })

  it('period shortcuts replace only the date range', () => {
    const q = (p: Parameters<typeof buildExportQuery>[1], sd = 1) =>
      buildExportQuery(filters, p, TODAY, sd)
    expect(q('this-month')).toMatchObject({ from: '2026-12-01', to: '2026-12-31', kind: 'expense' })
    expect(q('last-month')).toMatchObject({ from: '2026-11-01', to: '2026-11-30' })
    expect(q('this-year')).toMatchObject({ from: '2026-01-01', to: '2026-12-31' })
    const all = q('all')
    expect(all.from).toBeUndefined()
    expect(all.to).toBeUndefined()
    expect(all.q).toBe('kopi')
  })

  it('honours period_start_day', () => {
    const q = (p: 'this-month' | 'last-month') => buildExportQuery(f(), p, TODAY, 25)
    expect(q('this-month')).toEqual({ from: '2026-11-25', to: '2026-12-24' })
    expect(q('last-month')).toEqual({ from: '2026-10-25', to: '2026-11-24' })
  })

  it('builds the export path', () => {
    expect(exportPath(5, { kind: 'income', from: '2026-12-01' })).toBe(
      '/groups/5/transactions/export?kind=income&from=2026-12-01',
    )
    expect(exportPath(5, {})).toBe('/groups/5/transactions/export')
  })
})

describe('filenameFromDisposition', () => {
  it('reads quoted, bare and RFC 5987 filenames', () => {
    expect(
      filenameFromDisposition(
        'attachment; filename="kemanaduit-transaksi-2026-12-01_2026-12-31.xlsx"',
      ),
    ).toBe('kemanaduit-transaksi-2026-12-01_2026-12-31.xlsx')
    expect(filenameFromDisposition('attachment; filename=kemanaduit-transaksi-semua.xlsx')).toBe(
      'kemanaduit-transaksi-semua.xlsx',
    )
    expect(
      filenameFromDisposition(
        `attachment; filename="fallback.xlsx"; filename*=UTF-8''laporan%20Desember.xlsx`,
      ),
    ).toBe('laporan Desember.xlsx')
  })

  it('falls back on missing or unsafe names', () => {
    expect(filenameFromDisposition(null)).toBe('kemanaduit-transaksi.xlsx')
    expect(filenameFromDisposition('attachment')).toBe('kemanaduit-transaksi.xlsx')
    expect(filenameFromDisposition('attachment; filename=".."')).toBe('kemanaduit-transaksi.xlsx')
    expect(filenameFromDisposition('attachment; filename="../../etc/x.xlsx"')).toBe('....etcx.xlsx')
  })
})

describe('labels', () => {
  it('describes the range and filters in Indonesian', () => {
    expect(rangeLabel({ from: '2026-12-01', to: '2026-12-31' })).toBe('1 Des 2026 – 31 Des 2026')
    expect(rangeLabel({ from: null, to: null })).toBe('Semua waktu')
    expect(rangeLabel({ from: '2026-12-01', to: null })).toBe('Sejak 1 Des 2026')
    expect(
      describeFilters(f({ kind: 'expense', category_id: 1, q: 'kopi' }), { category: 'Makanan' }),
    ).toEqual(['Hanya pengeluaran', 'Kategori Makanan', 'Cari “kopi”'])
    expect(describeFilters(f())).toEqual([])
  })
})

describe('downloadXlsx', () => {
  const fetchMock = vi.fn<typeof fetch>()

  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
    vi.useRealTimers()
  })

  it('fetches with credentials, saves via an object URL and revokes it', async () => {
    vi.useFakeTimers()
    vi.stubGlobal('fetch', fetchMock)
    const create = vi.fn(() => 'blob:x')
    const revoke = vi.fn()
    vi.stubGlobal('URL', Object.assign(URL, { createObjectURL: create, revokeObjectURL: revoke }))
    const click = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {})
    fetchMock.mockResolvedValue(
      new Response(new Blob(['PK']), {
        status: 200,
        headers: {
          'Content-Disposition': 'attachment; filename="kemanaduit-transaksi-semua.xlsx"',
        },
      }),
    )

    const name = await downloadXlsx(7, { kind: 'expense', q: 'kopi' })

    expect(name).toBe('kemanaduit-transaksi-semua.xlsx')
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/groups/7/transactions/export?kind=expense&q=kopi')
    expect(init?.credentials).toBe('include')
    expect(init?.method).toBe('GET')
    expect(click).toHaveBeenCalledOnce()
    const a = click.mock.contexts[0] as HTMLAnchorElement
    expect(a.download).toBe('kemanaduit-transaksi-semua.xlsx')
    expect(a.isConnected).toBe(false)
    vi.runAllTimers()
    expect(revoke).toHaveBeenCalledWith('blob:x')
  })

  it('throws the server message on an error', async () => {
    vi.stubGlobal('fetch', fetchMock)
    fetchMock.mockResolvedValue(
      new Response(JSON.stringify({ error: 'validation', message: 'Parameter tidak valid.' }), {
        status: 422,
      }),
    )
    const err = await downloadXlsx(7, {}).catch((e: unknown) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect((err as ApiError).message).toBe('Parameter tidak valid.')
  })
})
