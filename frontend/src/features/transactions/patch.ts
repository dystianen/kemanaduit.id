import type { Tx, TxKind, TxPatch } from '@/shared/api/types'

/** What `TxFormModal` emits on submit. */
export interface TxFormPayload {
  kind: TxKind
  amount: number
  category_id: number | null
  wallet_id: number
  note: string
  occurred_on: string
}

/** PATCH body with only the fields that differ from `initial` (`category_id: null` clears it). */
export function txPatch(initial: Tx, p: TxFormPayload): TxPatch {
  const out: TxPatch = {}
  if (p.kind !== initial.kind) out.kind = p.kind
  if (p.amount !== initial.amount) out.amount = p.amount
  if (p.category_id !== (initial.category?.id ?? null)) out.category_id = p.category_id
  if (p.wallet_id !== initial.wallet.id) out.wallet_id = p.wallet_id
  if (p.note !== initial.note) out.note = p.note
  if (p.occurred_on !== initial.occurred_on) out.occurred_on = p.occurred_on
  return out
}
