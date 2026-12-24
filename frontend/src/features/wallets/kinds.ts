import { Banknote, CircleDashed, Landmark, Smartphone } from 'lucide-vue-next'
import type { Component } from 'vue'
import type { WalletKind } from '@/shared/api/types'

export const walletIcons: Record<WalletKind, Component> = {
  cash: Banknote,
  bank: Landmark,
  ewallet: Smartphone,
  other: CircleDashed,
}

export const WALLET_KINDS: readonly WalletKind[] = ['cash', 'bank', 'ewallet', 'other']

/** i18n key of a wallet kind's label (`Tunai` / `Cash`, …). */
export const walletKindKey = (kind: WalletKind) => `wallets.kinds.${kind}`
