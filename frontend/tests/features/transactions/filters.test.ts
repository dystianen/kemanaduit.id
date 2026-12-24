import { describe, expect, it } from 'vitest'
import {
  activeFilterCount,
  emptyFilters,
  filtersFromQuery,
  filtersToQuery,
  toApiFilter,
} from '@/features/transactions/filters'

describe('transaction filters <-> URL query', () => {
  it('round-trips every filter through the query string', () => {
    const f = {
      kind: 'expense' as const,
      category_id: 3,
      wallet_id: 4,
      created_by: 7,
      from: '2026-12-01',
      to: '2026-12-24',
      q: 'kopi',
    }
    const query = filtersToQuery(f)
    expect(query).toEqual({
      kind: 'expense',
      category: '3',
      wallet: '4',
      member: '7',
      from: '2026-12-01',
      to: '2026-12-24',
      q: 'kopi',
    })
    expect(filtersFromQuery(query)).toEqual(f)
  })

  it('omits empty filters and ignores invalid query values', () => {
    expect(filtersToQuery(emptyFilters())).toEqual({})
    expect(
      filtersFromQuery({
        kind: 'lainnya',
        category: 'abc',
        wallet: '-1',
        from: '24/12/2026',
        q: ['x'],
      }),
    ).toEqual(emptyFilters())
  })

  it('maps to API params and counts sheet filters (search excluded)', () => {
    const f = { ...emptyFilters(), kind: 'income' as const, created_by: 2, q: ' gaji ' }
    expect(toApiFilter(f)).toEqual({ kind: 'income', created_by: 2, q: 'gaji' })
    expect(activeFilterCount(f)).toBe(2)
  })
})
