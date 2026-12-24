import { apiBlob, withQuery } from '@/shared/api/client'
import type { TxFilter } from '@/shared/api/types'
import { fromIsoDate, periodRange, shiftPeriod } from '@/shared/lib/period'
import { toApiFilter, type TxFilters } from './filters'

/** Period shortcut of the export dialog. `filter` keeps the page's own date range. */
export type ExportPeriod = 'filter' | 'this-month' | 'last-month' | 'this-year' | 'all'

export const EXPORT_PERIODS: { value: ExportPeriod; label: string }[] = [
  { value: 'filter', label: 'Sesuai filter' },
  { value: 'this-month', label: 'Bulan ini' },
  { value: 'last-month', label: 'Bulan lalu' },
  { value: 'this-year', label: 'Tahun ini' },
  { value: 'all', label: 'Semua' },
]

export const FALLBACK_FILENAME = 'northstar-transaksi.xlsx'

export interface ExportRange {
  from: string | null
  to: string | null
}

/** Date range for a shortcut. `today` is the user's calendar date (`YYYY-MM-DD`). */
export function exportRange(
  period: ExportPeriod,
  filters: Pick<TxFilters, 'from' | 'to'>,
  today: string,
  startDay: number,
): ExportRange {
  const t = fromIsoDate(today)
  switch (period) {
    case 'filter':
      return { from: filters.from, to: filters.to }
    case 'this-month':
      return periodRange('month', t, startDay)
    case 'last-month':
      return periodRange('month', fromIsoDate(shiftPeriod('month', today, -1, startDay)), startDay)
    case 'this-year':
      return periodRange('year', t, startDay)
    case 'all':
      return { from: null, to: null }
  }
}

/** API query: every page filter, with the date range replaced by the chosen shortcut. */
export function buildExportQuery(
  filters: TxFilters,
  period: ExportPeriod,
  today: string,
  startDay: number,
): TxFilter {
  const { from, to } = exportRange(period, filters, today, startDay)
  return toApiFilter({ ...filters, from, to })
}

export function exportPath(gid: number, query: TxFilter): string {
  return withQuery(`/groups/${gid}/transactions/export`, { ...query })
}

/**
 * Filename from a `Content-Disposition` header (`filename*=UTF-8''…` wins over `filename="…"`).
 * Path separators and control characters are stripped; anything unusable → fallback.
 */
export function filenameFromDisposition(header: string | null | undefined): string {
  if (!header) return FALLBACK_FILENAME
  let name: string | null = null
  const star = /filename\*\s*=\s*(?:UTF-8|utf-8)''([^;]+)/.exec(header)
  if (star) {
    try {
      name = decodeURIComponent(star[1].trim().replace(/^"|"$/g, ''))
    } catch {
      name = null
    }
  }
  if (!name) {
    const plain = /filename\s*=\s*(?:"((?:[^"\\]|\\.)*)"|([^;]+))/.exec(header)
    if (plain) name = (plain[1] ?? plain[2] ?? '').replace(/\\(.)/g, '$1').trim()
  }
  // eslint-disable-next-line no-control-regex
  const safe = (name ?? '').replace(/[/\\\u0000-\u001f]/g, '').trim()
  return safe && safe !== '.' && safe !== '..' ? safe : FALLBACK_FILENAME
}

const MONTHS_SHORT = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'Mei',
  'Jun',
  'Jul',
  'Agu',
  'Sep',
  'Okt',
  'Nov',
  'Des',
]
const day = (iso: string) => {
  const d = fromIsoDate(iso)
  return `${d.getDate()} ${MONTHS_SHORT[d.getMonth()]} ${d.getFullYear()}`
}

/** "1 Des 2026 – 31 Des 2026", "Sejak …", "Sampai …", "Semua waktu". */
export function rangeLabel(r: ExportRange): string {
  if (r.from && r.to) return `${day(r.from)} – ${day(r.to)}`
  if (r.from) return `Sejak ${day(r.from)}`
  if (r.to) return `Sampai ${day(r.to)}`
  return 'Semua waktu'
}

export interface FilterNames {
  category?: string | null
  wallet?: string | null
  member?: string | null
}

/** Plain-Indonesian list of the non-date filters, e.g. `["Pengeluaran", "Kategori Makanan", "Cari “kopi”"]`. */
export function describeFilters(f: TxFilters, names: FilterNames = {}): string[] {
  const out: string[] = []
  if (f.kind) out.push(f.kind === 'income' ? 'Hanya pemasukan' : 'Hanya pengeluaran')
  if (f.category_id != null) out.push(`Kategori ${names.category ?? 'terpilih'}`)
  if (f.wallet_id != null) out.push(`Kantong ${names.wallet ?? 'terpilih'}`)
  if (f.created_by != null) out.push(`Dicatat oleh ${names.member ?? 'anggota terpilih'}`)
  const q = f.q.trim()
  if (q) out.push(`Cari “${q}”`)
  return out
}

/** Saves a blob through a temporary `<a download>`; the object URL is always revoked. */
export function saveBlob(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob)
  try {
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.rel = 'noopener'
    a.style.display = 'none'
    document.body.appendChild(a)
    a.click()
    a.remove()
  } finally {
    // Give the browser a tick to start the download before the URL dies.
    setTimeout(() => URL.revokeObjectURL(url), 0)
  }
}

/** Fetches the export with the session cookie and saves it. Returns the filename used. */
export async function downloadXlsx(gid: number, query: TxFilter): Promise<string> {
  const { blob, disposition } = await apiBlob(
    exportPath(gid, query),
    'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  )
  const filename = filenameFromDisposition(disposition)
  saveBlob(blob, filename)
  return filename
}
