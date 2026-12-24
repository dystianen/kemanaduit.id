import type { LocationQuery } from 'vue-router'
import type { TxFilter, TxKind } from '@/shared/api/types'

/** Filters of the transactions page; `null`/`''` = not set. */
export interface TxFilters {
  kind: TxKind | null
  category_id: number | null
  wallet_id: number | null
  created_by: number | null
  from: string | null
  to: string | null
  q: string
}

export const emptyFilters = (): TxFilters => ({
  kind: null,
  category_id: null,
  wallet_id: null,
  created_by: null,
  from: null,
  to: null,
  q: '',
})

/** URL query key per id filter (short, human-readable URLs). */
const ID_KEYS = { category_id: 'category', wallet_id: 'wallet', created_by: 'member' } as const

const one = (v: LocationQuery[string] | undefined): string | null =>
  typeof v === 'string' ? v : null

const id = (v: LocationQuery[string] | undefined): number | null => {
  const s = one(v)
  if (s == null || !/^[1-9]\d{0,17}$/.test(s)) return null
  const n = Number(s)
  return Number.isSafeInteger(n) ? n : null
}

/** A real calendar date `YYYY-MM-DD` (rejects e.g. `2026-02-30`). */
const isoDate = (v: LocationQuery[string] | undefined): string | null => {
  const s = one(v)
  const m = s == null ? null : /^(\d{4})-(\d{2})-(\d{2})$/.exec(s)
  if (!m) return null
  const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])]
  const t = new Date(Date.UTC(y, mo - 1, d))
  return t.getUTCFullYear() === y && t.getUTCMonth() === mo - 1 && t.getUTCDate() === d ? s : null
}

/** Invalid or repeated query values are ignored instead of reaching the API (which would 422). */
export function filtersFromQuery(query: LocationQuery): TxFilters {
  const kind = one(query.kind)
  let from = isoDate(query.from)
  let to = isoDate(query.to)
  // An inverted range matches nothing: drop it rather than show an empty list.
  if (from && to && from > to) from = to = null
  return {
    kind: kind === 'income' || kind === 'expense' ? kind : null,
    category_id: id(query[ID_KEYS.category_id]),
    wallet_id: id(query[ID_KEYS.wallet_id]),
    created_by: id(query[ID_KEYS.created_by]),
    from,
    to,
    q: one(query.q) ?? '',
  }
}

export function filtersToQuery(f: TxFilters): Record<string, string> {
  const out: Record<string, string> = {}
  if (f.kind) out.kind = f.kind
  for (const key of Object.keys(ID_KEYS) as (keyof typeof ID_KEYS)[]) {
    const v = f[key]
    if (v != null) out[ID_KEYS[key]] = String(v)
  }
  if (f.from) out.from = f.from
  if (f.to) out.to = f.to
  if (f.q.trim()) out.q = f.q.trim()
  return out
}

export function toApiFilter(f: TxFilters): TxFilter {
  const out: TxFilter = {}
  if (f.kind) out.kind = f.kind
  if (f.category_id != null) out.category_id = f.category_id
  if (f.wallet_id != null) out.wallet_id = f.wallet_id
  if (f.created_by != null) out.created_by = f.created_by
  if (f.from) out.from = f.from
  if (f.to) out.to = f.to
  if (f.q.trim()) out.q = f.q.trim()
  return out
}

/** Filters set in the filter panel; the search box is visible on its own and not counted. */
export function activeFilterCount(f: TxFilters): number {
  return [f.kind, f.category_id, f.wallet_id, f.created_by, f.from, f.to].filter((v) => v != null)
    .length
}
