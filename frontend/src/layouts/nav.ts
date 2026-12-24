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
  /** i18n key of the label. */
  labelKey: string
  icon: Component
}

/** Main dashboard sections, in rail order. `name` is the route name. */
export const mainNav: NavItem[] = [
  { name: 'overview', labelKey: 'nav.overview', icon: LayoutGrid },
  { name: 'transactions', labelKey: 'nav.transactions', icon: ArrowLeftRight },
  { name: 'wallets', labelKey: 'nav.wallets', icon: WalletCards },
  { name: 'categories', labelKey: 'nav.categories', icon: Tags },
  { name: 'summary', labelKey: 'nav.summary', icon: ChartPie },
  { name: 'groups', labelKey: 'nav.groups', icon: Users },
]

export const settingsNav: NavItem = { name: 'settings', labelKey: 'nav.settings', icon: Settings }

export const telegramUrl = (botUsername: string) => `https://t.me/${botUsername}`
