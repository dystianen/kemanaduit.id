import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import TxList from '@/features/transactions/components/TxList.vue'
import type { Me, Transfer, Tx } from '@/shared/api/types'

function tx(id: number, kind: Tx['kind'], amount: number, occurred_on: string, note: string): Tx {
  return {
    id,
    short_id: `abc${id}x`,
    kind,
    amount,
    note,
    occurred_on,
    source: 'telegram',
    category: { id: 1, name: 'Makanan & Minuman', icon: '🍜', color: '#ff7a1a' },
    wallet: { id: 1, name: 'Tunai' },
    created_by: { id: 7, display_name: 'Budi' },
    created_at: `${occurred_on}T10:00:00+07:00`,
  }
}

const items: Tx[] = [
  tx(1, 'expense', 18000, '2026-12-24', 'kopi'),
  tx(2, 'income', 5000000, '2026-12-24', 'gaji'),
  tx(3, 'expense', 5000, '2026-12-23', 'parkir'),
]

function me(isPersonal: boolean): Me {
  return {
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
    groups: [{ id: 1, name: 'G', is_personal: isPersonal, role: 'owner', member_count: 2 }],
  }
}

describe('TxList', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('groups rows by occurred_on with one header per date', () => {
    useSessionStore().me = me(true)
    const w = mount(TxList, { props: { items } })
    const headers = w.findAll('[data-test="tx-date"]')
    expect(headers.map((h) => h.text())).toEqual(['24 Des 2026', '23 Des 2026'])
    expect(w.findAll('[data-test="tx-row"]')).toHaveLength(3)
  })

  it('merges transfers in by date, with wallets and fee', async () => {
    useSessionStore().me = me(true)
    const tr: Transfer = {
      id: 9,
      from_wallet: { id: 1, name: 'BCA' },
      to_wallet: { id: 2, name: 'GoPay' },
      amount: 200000,
      fee: 2500,
      fee_tx_id: 50,
      note: '',
      occurred_on: '2026-12-23',
      source: 'web',
      created_by: { id: 7, display_name: 'Budi' },
      created_at: '2026-12-23T12:00:00+07:00',
    }
    const w = mount(TxList, { props: { items, transfers: [tr] } })
    const days = w.findAll('section')
    expect(days).toHaveLength(2)
    const rows = days[1]!.findAll('li')
    expect(rows[0]!.attributes('data-test')).toBe('tx-transfer-row')
    expect(rows[0]!.text()).toContain('BCA')
    expect(rows[0]!.text()).toContain('GoPay')
    expect(rows[0]!.text()).toContain('biaya Rp2.500')
    expect(rows[1]!.attributes('data-test')).toBe('tx-row')
    await rows[0]!.findAll('button')[1]!.trigger('click')
    expect(w.emitted('deleteTransfer')?.[0]).toEqual([tr])
  })

  it('prefixes income with + and expense with −', () => {
    useSessionStore().me = me(true)
    const w = mount(TxList, { props: { items } })
    const amounts = w.findAll('[data-test="tx-amount"]').map((a) => a.text())
    expect(amounts).toEqual(['−Rp18.000', '+Rp5.000.000', '−Rp5.000'])
  })

  it('shows the author only in a shared group', () => {
    useSessionStore().me = me(true)
    expect(mount(TxList, { props: { items } }).text()).not.toContain('Oleh: Budi')
    useSessionStore().me = me(false)
    expect(mount(TxList, { props: { items } }).text()).toContain('Oleh: Budi')
  })

  it('emits edit/delete from row actions, hidden when compact', async () => {
    useSessionStore().me = me(true)
    const w = mount(TxList, { props: { items } })
    await w.find('button[aria-label="Ubah transaksi kopi Rp18.000, 24 Des 2026"]').trigger('click')
    await w
      .find('button[aria-label="Hapus transaksi parkir Rp5.000, 23 Des 2026"]')
      .trigger('click')
    expect(w.emitted('edit')?.[0]).toEqual([items[0]])
    expect(w.emitted('delete')?.[0]).toEqual([items[2]])

    const compact = mount(TxList, { props: { items, compact: true } })
    expect(compact.findAll('button')).toHaveLength(0)
  })
})
