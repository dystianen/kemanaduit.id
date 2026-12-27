import type { Locale } from '@/shared/i18n'

/** One exchange in the hero chat: what the user types and the bot's real reply format. */
export interface DemoTurn {
  message: string
  header: string
  icon: string
  title: string
  amount: string
  detail: string
  total: string
  code: string
  reward: string
}

/*
 * Mirrors backend/src/telegram/format.rs (`recorded`): header, icon + note, amount,
 * category · wallet, the day's running total, the short code and the XP/streak line, so the
 * demo shows what the bot really sends.
 */
export const demoTurns: Record<Locale, DemoTurn[]> = {
  id: [
    {
      message: 'kopi susu 18rb',
      header: '✅ Pengeluaran tercatat',
      icon: '🍜',
      title: 'Kopi susu',
      amount: 'Rp18.000',
      detail: 'Makanan & Minuman · dari Tunai',
      total: 'Pengeluaran hari ini: Rp18.000',
      code: 'Kode: KYS03',
      reward: '✨ +10 XP · 🔥 2 hari',
    },
    {
      message: 'parkir 2k pake gopay',
      header: '✅ Pengeluaran tercatat',
      icon: '🚗',
      title: 'Parkir',
      amount: 'Rp2.000',
      detail: 'Transportasi · dari GoPay',
      total: 'Pengeluaran hari ini: Rp20.000',
      code: 'Kode: P2K7Q',
      reward: '✨ +10 XP · 🔥 2 hari',
    },
    {
      message: '+gaji 8jt',
      header: '✅ Pemasukan tercatat',
      icon: '💼',
      title: 'Gaji',
      amount: 'Rp8.000.000',
      detail: 'Gaji · masuk ke Tunai',
      total: 'Pemasukan hari ini: Rp8.000.000',
      code: 'Kode: G8J1M',
      reward: '✨ +10 XP · 🔥 2 hari',
    },
  ],
  en: [
    {
      message: 'iced coffee 18k',
      header: '✅ Expense recorded',
      icon: '🍜',
      title: 'Iced coffee',
      amount: 'Rp18,000',
      detail: 'Food & Drinks · from Cash',
      total: 'Spent today: Rp18,000',
      code: 'Code: KYS03',
      reward: '✨ +10 XP · 🔥 2 days',
    },
    {
      message: 'parking 2k with gopay',
      header: '✅ Expense recorded',
      icon: '🚗',
      title: 'Parking',
      amount: 'Rp2,000',
      detail: 'Transport · from GoPay',
      total: 'Spent today: Rp20,000',
      code: 'Code: P2K7Q',
      reward: '✨ +10 XP · 🔥 2 days',
    },
    {
      message: '+salary 8m',
      header: '✅ Income recorded',
      icon: '💼',
      title: 'Salary',
      amount: 'Rp8,000,000',
      detail: 'Salary · into Cash',
      total: 'Income today: Rp8,000,000',
      code: 'Code: G8J1M',
      reward: '✨ +10 XP · 🔥 2 days',
    },
  ],
}
