import { describe, expect, it } from 'vitest'
import { txPatch } from '@/features/transactions/patch'
import type { Tx } from '@/shared/api/types'

const tx: Tx = {
  id: 1,
  short_id: 'abcde',
  kind: 'expense',
  amount: 18000,
  note: 'kopi',
  occurred_on: '2026-12-24',
  source: 'web',
  category: { id: 3, name: 'Makanan', icon: '🍜', color: '#ff7a1a' },
  wallet: { id: 10, name: 'Tunai' },
  created_by: { id: 7, display_name: 'Budi' },
  created_at: '2026-12-24T10:00:00+07:00',
}
const same = {
  kind: tx.kind,
  amount: tx.amount,
  category_id: 3,
  wallet_id: 10,
  note: tx.note,
  occurred_on: tx.occurred_on,
}

describe('txPatch', () => {
  it('is empty when nothing changed', () => {
    expect(txPatch(tx, same)).toEqual({})
  })

  it('sends only changed fields', () => {
    expect(txPatch(tx, { ...same, amount: 20000, note: 'kopi susu' })).toEqual({
      amount: 20000,
      note: 'kopi susu',
    })
  })

  it('sends category_id null when the category is cleared', () => {
    expect(txPatch(tx, { ...same, category_id: null })).toEqual({ category_id: null })
  })
})
