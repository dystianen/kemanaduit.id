import {
  ArrowLeftRight,
  ChartPie,
  LayoutGrid,
  Settings,
  Tags,
  Users,
  WalletCards,
} from 'lucide-vue-next'
import type { Component } from 'vue'

export interface NavItem {
  name: string
  label: string
  icon: Component
}

/** Main dashboard sections, in rail order. `name` is the route name. */
export const mainNav: NavItem[] = [
  { name: 'overview', label: 'Overview', icon: LayoutGrid },
  { name: 'transactions', label: 'Transaksi', icon: ArrowLeftRight },
  { name: 'wallets', label: 'Kantong', icon: WalletCards },
  { name: 'categories', label: 'Kategori', icon: Tags },
  { name: 'summary', label: 'Summary', icon: ChartPie },
  { name: 'groups', label: 'Grup', icon: Users },
]

export const settingsNav: NavItem = { name: 'settings', label: 'Pengaturan', icon: Settings }

export const telegramUrl = (botUsername: string) => `https://t.me/${botUsername}`
