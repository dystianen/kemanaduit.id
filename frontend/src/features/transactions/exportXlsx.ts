import { apiBlob, withQuery } from '@/shared/api/client'
import type { TxFilter } from '@/shared/api/types'
import { t } from '@/shared/i18n'
import { formatShortDate, fromIsoDate, periodRange, shiftPeriod } from '@/shared/lib/period'
import { toApiFilter, type TxFilters } from './filters'

/** Period shortcut of the export dialog. `filter` keeps the page's own date range. */
export type ExportPeriod = 'filter' | 'this-month' | 'last-month' | 'this-year' | 'all'

/** `labelKey`: i18n key of the shortcut's button label. */
export const EXPORT_PERIODS: { value: ExportPeriod; labelKey: string }[] = [
  { value: 'filter', labelKey: 'transactions.exportModal.periods.filter' },
  { value: 'this-month', labelKey: 'transactions.exportModal.periods.thisMonth' },
  { value: 'last-month', labelKey: 'transactions.exportModal.periods.lastMonth' },
  { value: 'this-year', labelKey: 'transactions.exportModal.periods.thisYear' },
  { value: 'all', labelKey: 'transactions.exportModal.periods.all' },
]

export const FALLBACK_FILENAME = 'kemanaduit-transaksi.xlsx'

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
  const todayDate = fromIsoDate(today)
  switch (period) {
    case 'filter':
      return { from: filters.from, to: filters.to }
    case 'this-month':
      return periodRange('month', todayDate, startDay)
    case 'last-month':
      return periodRange('month', fromIsoDate(shiftPeriod('month', today, -1, startDay)), startDay)
    case 'this-year':
      return periodRange('year', todayDate, startDay)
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

/** "1 Des 2026 – 31 Des 2026", "Sejak …", "Sampai …", "Semua waktu". */
export function rangeLabel(r: ExportRange): string {
  if (r.from && r.to) return `${formatShortDate(r.from)} – ${formatShortDate(r.to)}`
  if (r.from) return t('transactions.exportModal.since', { date: formatShortDate(r.from) })
  if (r.to) return t('transactions.exportModal.until', { date: formatShortDate(r.to) })
  return t('transactions.exportModal.allTime')
}

export interface FilterNames {
  category?: string | null
  wallet?: string | null
  member?: string | null
}

/** Plain-language list (UI language) of the non-date filters, e.g. `["Pengeluaran", "Kategori Makanan", "Cari “kopi”"]`. */
export function describeFilters(f: TxFilters, names: FilterNames = {}): string[] {
  const m = (key: string, values?: Record<string, string>) =>
    t(`transactions.exportModal.${key}`, values ?? {})
  const out: string[] = []
  if (f.kind) out.push(m(f.kind === 'income' ? 'onlyIncome' : 'onlyExpense'))
  if (f.category_id != null) out.push(m('byCategory', { name: names.category ?? m('selected') }))
  if (f.wallet_id != null) out.push(m('byWallet', { name: names.wallet ?? m('selected') }))
  if (f.created_by != null) out.push(m('byMember', { name: names.member ?? m('selectedMember') }))
  const q = f.q.trim()
  if (q) out.push(m('search', { q }))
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
