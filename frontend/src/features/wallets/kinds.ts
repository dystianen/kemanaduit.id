import { Banknote, CircleDashed, Landmark, Smartphone } from 'lucide-vue-next'
import type { Component } from 'vue'
import type { WalletKind } from '@/shared/api/types'

export const walletIcons: Record<WalletKind, Component> = {
  cash: Banknote,
  bank: Landmark,
  ewallet: Smartphone,
  other: CircleDashed,
}

export const walletKinds: Record<WalletKind, string> = {
  cash: 'Tunai',
  bank: 'Bank',
  ewallet: 'E-wallet',
  other: 'Lainnya',
}
