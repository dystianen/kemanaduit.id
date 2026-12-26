<script setup lang="ts">
import { Pencil, Plus } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { useCreateWallet, useUpdateWallet, useWallets } from '@/features/wallets/api'
import WalletFormModal from '@/features/wallets/components/WalletFormModal.vue'
import { walletIcons, walletKindKey } from '@/features/wallets/kinds'
import { ApiError } from '@/shared/api/client'
import type { Wallet, WalletInput } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import AppButton from '@/shared/ui/AppButton.vue'
import { useToast } from '@/shared/ui/useToast'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)

const list = useWallets(gid)
const wallets = computed(() =>
  [...(list.data.value ?? [])].sort((a, b) => Number(b.is_default) - Number(a.is_default)),
)
const create = useCreateWallet(gid)
const update = useUpdateWallet(gid)

const formOpen = ref(false)
const editing = ref<Wallet | null>(null)
const formError = ref<string | null>(null)
function open(w: Wallet | null) {
  editing.value = w
  formError.value = null
  formOpen.value = true
}
async function onSubmit(input: WalletInput) {
  formError.value = null
  try {
    if (editing.value) await update.mutateAsync({ id: editing.value.id, input })
    else await create.mutateAsync(input)
    formOpen.value = false
    toast.success(t('wallets.saved'))
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : t('wallets.saveFailed')
  }
}
</script>

<template>
  <div class="flex flex-col gap-3" data-test="setup-wallets">
    <ul class="flex flex-col gap-2">
      <li
        v-for="w in wallets"
        :key="w.id"
        class="flex items-center gap-3 rounded-inner bg-glass px-3 py-2.5"
        data-test="setup-wallet"
      >
        <span
          class="grid size-10 shrink-0 place-items-center rounded-full bg-glass-strong text-fg-muted"
          aria-hidden="true"
        >
          <component :is="walletIcons[w.kind]" :size="18" :stroke-width="1.75" />
        </span>
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-semibold text-fg">
            {{ w.name }}
            <span v-if="w.is_default" class="text-xs font-normal text-fg-subtle"
              >· {{ t('setup.wallets.main') }}</span
            >
          </p>
          <p class="text-xs text-fg-subtle">{{ t(walletKindKey(w.kind)) }}</p>
        </div>
        <span class="shrink-0 text-sm text-fg tabular-nums">{{ formatRupiah(w.balance) }}</span>
        <button
          type="button"
          class="grid size-10 shrink-0 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
          :aria-label="t('setup.wallets.edit', { name: w.name })"
          aria-haspopup="dialog"
          @click="open(w)"
        >
          <Pencil :size="16" :stroke-width="1.75" aria-hidden="true" />
        </button>
      </li>
    </ul>
    <AppButton
      variant="ghost"
      class="self-start"
      aria-haspopup="dialog"
      data-test="setup-wallet-add"
      @click="open(null)"
    >
      <Plus :size="18" :stroke-width="1.75" aria-hidden="true" />
      {{ t('setup.wallets.add') }}
    </AppButton>
    <WalletFormModal
      :open="formOpen"
      :initial="editing ?? undefined"
      :error="formError"
      :submitting="create.isPending.value || update.isPending.value"
      @submit="onSubmit"
      @close="formOpen = false"
    />
  </div>
</template>
