import {
  ArrowLeftRight,
  ChartPie,
  HandCoins,
  LayoutGrid,
  PiggyBank,
  Repeat,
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
  /** Shorter label for the mobile bottom bar, where cells are narrow. */
  shortKey?: string
  icon: Component
}

/** Main dashboard sections, in rail order. `name` is the route name. */
export const mainNav: NavItem[] = [
  { name: 'overview', labelKey: 'nav.overview', shortKey: 'nav.short.overview', icon: LayoutGrid },
  {
    name: 'transactions',
    labelKey: 'nav.transactions',
    shortKey: 'nav.short.transactions',
    icon: ArrowLeftRight,
  },
  { name: 'wallets', labelKey: 'nav.wallets', icon: WalletCards },
  { name: 'summary', labelKey: 'nav.summary', shortKey: 'nav.short.summary', icon: ChartPie },
  { name: 'recurring', labelKey: 'nav.recurring', icon: Repeat },
  { name: 'goals', labelKey: 'nav.goals', icon: PiggyBank },
  { name: 'debts', labelKey: 'nav.debts', icon: HandCoins },
  { name: 'groups', labelKey: 'nav.groups', icon: Users },
  { name: 'categories', labelKey: 'nav.categories', icon: Tags },
]

export const settingsNav: NavItem = { name: 'settings', labelKey: 'nav.settings', icon: Settings }

export const telegramUrl = (botUsername: string) => `https://t.me/${botUsername}`
