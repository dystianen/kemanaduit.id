<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import {
  ArrowLeftRight,
  ArrowRight,
  CloudOff,
  Pencil,
  PiggyBank,
  Plus,
  Star,
  Trash2,
  WalletCards,
} from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { Transfer, TransferInput, Wallet, WalletInput } from '@/shared/api/types'
import { formatDate, formatRupiah } from '@/shared/lib/format'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import {
  useCreateTransfer,
  useCreateWallet,
  useDeleteTransfer,
  useDeleteWallet,
  useTransfers,
  useUpdateTransfer,
  useUpdateWallet,
  useWallets,
} from '../api'
import TransferFormModal from '../components/TransferFormModal.vue'
import WalletFormModal from '../components/WalletFormModal.vue'
import { walletIcons, walletKindKey } from '../kinds'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)

const list = useWallets(gid)
// Default wallet first, then the server order.
const wallets = computed(() =>
  [...(list.data.value ?? [])].sort((a, b) => Number(b.is_default) - Number(a.is_default)),
)
const total = computed(() => wallets.value.reduce((s, w) => s + w.balance, 0))

// ---- Create / edit ---------------------------------------------------------------------------
const create = useCreateWallet(gid)
const update = useUpdateWallet(gid)
const formOpen = ref(false)
const editing = ref<Wallet | null>(null)
const formError = ref<string | null>(null)
const submitting = computed(() => create.isPending.value || update.isPending.value)

function openForm(w: Wallet | null) {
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
    if (!(e instanceof ApiError && e.status === 422)) toast.error(formError.value)
  }
}

// ---- Delete ----------------------------------------------------------------------------------
const remove = useDeleteWallet(gid)
const pendingDelete = ref<Wallet | null>(null)
async function confirmDelete() {
  const w = pendingDelete.value
  if (!w) return
  try {
    await remove.mutateAsync(w.id)
    pendingDelete.value = null
    toast.success(t('wallets.deleted'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('wallets.deleteFailed'))
  }
}

// ---- Transfers -------------------------------------------------------------------------------
const transfers = useTransfers(gid)
const createTransfer = useCreateTransfer(gid)
const updateTransfer = useUpdateTransfer(gid)
const removeTransfer = useDeleteTransfer(gid)
const transferOpen = ref(false)
const editingTransfer = ref<Transfer | null>(null)
const transferError = ref<string | null>(null)
const pendingTransferDelete = ref<Transfer | null>(null)
const canTransfer = computed(() => wallets.value.length >= 2)
const transferSubmitting = computed(
  () => createTransfer.isPending.value || updateTransfer.isPending.value,
)

function openTransfer(tr: Transfer | null) {
  editingTransfer.value = tr
  transferError.value = null
  transferOpen.value = true
}

async function onTransferSubmit(input: TransferInput) {
  transferError.value = null
  try {
    if (editingTransfer.value)
      await updateTransfer.mutateAsync({ id: editingTransfer.value.id, input })
    else await createTransfer.mutateAsync(input)
    transferOpen.value = false
    toast.success(t('transfers.saved'))
  } catch (e) {
    transferError.value = e instanceof ApiError ? e.message : t('transfers.saveFailed')
    if (!(e instanceof ApiError && e.status === 422)) toast.error(transferError.value)
  }
}

async function confirmTransferDelete() {
  const tr = pendingTransferDelete.value
  if (!tr) return
  try {
    await removeTransfer.mutateAsync(tr.id)
    pendingTransferDelete.value = null
    toast.success(t('transfers.deleted'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('transfers.deleteFailed'))
  }
}

// The open forms and pending deletes refer to the old group's wallets.
watch(gid, (now, before) => {
  if (now === before) return
  formOpen.value = false
  pendingDelete.value = null
  transferOpen.value = false
  pendingTransferDelete.value = null
})

const money = formatRupiah
const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : t('errors.checkConnection')
</script>

<template>
  <div class="stagger flex flex-col gap-5">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="max-w-xl text-[15px] text-fg-muted">
        {{ t('wallets.intro') }}
      </p>
      <div class="flex flex-wrap gap-2">
        <AppButton
          variant="ghost"
          aria-haspopup="dialog"
          data-test="transfer-open"
          :disabled="!canTransfer"
          :title="canTransfer ? undefined : t('transfers.needTwo')"
          @click="openTransfer(null)"
        >
          <ArrowLeftRight :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('transfers.button') }}
        </AppButton>
        <AppButton variant="accent" aria-haspopup="dialog" @click="openForm(null)">
          <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('wallets.add') }}
        </AppButton>
      </div>
    </div>

    <EmptyState
      v-if="list.isError.value"
      :title="t('wallets.loadFailed')"
      :description="errorMessage(list.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="list.isFetching.value" @click="list.refetch()">{{
        t('common.retry')
      }}</AppButton>
    </EmptyState>

    <template v-else>
      <GlassCard
        as="section"
        padding="none"
        strong
        class="relative overflow-hidden p-5 md:p-8"
        aria-labelledby="wallet-total-label"
      >
        <div class="relative flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
          <div class="min-w-0">
            <p id="wallet-total-label" class="text-sm text-fg-muted">
              {{ t('common.totalBalance') }}
            </p>
            <Skeleton v-if="list.isPending.value" class="mt-2 h-14 w-64 max-w-full" />
            <p
              v-else
              data-test="wallet-total"
              :class="[
                'mt-1 font-display text-[clamp(2.25rem,1.6rem+3vw,3.5rem)] leading-none font-semibold tracking-tight tabular-nums [overflow-wrap:anywhere]',
                total < 0 ? 'text-expense' : 'text-fg',
              ]"
            >
              <AnimatedAmount :value="total" />
            </p>
          </div>
          <p v-if="!list.isPending.value" class="text-sm text-fg-muted tabular-nums">
            {{ t('wallets.count', wallets.length) }}
          </p>
        </div>
      </GlassCard>

      <div
        v-if="list.isPending.value"
        class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3"
        aria-busy="true"
      >
        <Skeleton v-for="i in 3" :key="i" rounded="card" class="h-52" />
      </div>

      <EmptyState
        v-else-if="wallets.length === 0"
        :title="t('wallets.emptyTitle')"
        :description="t('wallets.emptyDesc')"
        :icon="WalletCards"
      />

      <ul
        v-else
        class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3"
        :aria-label="t('wallets.listAria')"
      >
        <li v-for="w in wallets" :key="w.id">
          <GlassCard
            as="article"
            padding="none"
            data-test="wallet-card"
            class="flex h-full flex-col gap-5 p-4 md:p-5"
          >
            <div class="flex items-center gap-3">
              <span
                :class="[
                  'grid size-12 shrink-0 place-items-center rounded-control',
                  w.is_default ? 'bg-accent/15 text-accent' : 'bg-glass-strong text-fg-muted',
                ]"
                aria-hidden="true"
              >
                <component :is="walletIcons[w.kind]" :size="20" :stroke-width="1.75" />
              </span>
              <div class="min-w-0 flex-1">
                <h3 class="truncate font-sans text-base font-semibold tracking-normal text-fg">
                  {{ w.name }}
                </h3>
                <p class="flex items-center gap-2 text-xs text-fg-subtle">
                  {{ t(walletKindKey(w.kind)) }}
                  <span
                    v-if="w.is_default"
                    class="inline-flex items-center gap-1 rounded-full bg-accent/15 px-2 py-0.5 font-semibold text-accent"
                  >
                    <Star :size="11" :stroke-width="2" fill="currentColor" aria-hidden="true" />
                    {{ t('wallets.default') }}
                  </span>
                </p>
              </div>
              <div class="-mr-1.5 flex shrink-0">
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="t('wallets.editAria', { name: w.name })"
                  aria-haspopup="dialog"
                  @click="openForm(w)"
                >
                  <Pencil :size="18" :stroke-width="1.75" aria-hidden="true" />
                </button>
                <button
                  v-if="!w.is_default"
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
                  :aria-label="t('wallets.deleteAria', { name: w.name })"
                  aria-haspopup="dialog"
                  @click="pendingDelete = w"
                >
                  <Trash2 :size="18" :stroke-width="1.75" aria-hidden="true" />
                </button>
              </div>
            </div>

            <div>
              <p class="text-xs text-fg-subtle">{{ t('wallets.balance') }}</p>
              <p
                :class="[
                  'font-display text-[28px] leading-tight font-semibold tabular-nums [overflow-wrap:anywhere]',
                  w.balance < 0 ? 'text-expense' : 'text-fg',
                ]"
              >
                {{ money(w.balance) }}
              </p>
              <p class="mt-0.5 text-xs text-fg-subtle tabular-nums">
                {{ t('wallets.initialBalanceOf', { amount: money(w.initial_balance) }) }}
              </p>
              <p
                v-if="w.savings_goal"
                class="mt-2 inline-flex max-w-full items-center gap-1.5 rounded-full bg-accent/15 px-2.5 py-1 text-xs font-semibold text-accent"
                data-test="wallet-savings"
              >
                <PiggyBank :size="13" :stroke-width="2" class="shrink-0" aria-hidden="true" />
                <span class="truncate">{{
                  t('wallets.savingsFor', { goal: w.savings_goal })
                }}</span>
              </p>
              <dl
                v-else-if="w.reserved > 0"
                class="mt-2 grid grid-cols-2 gap-2 text-xs tabular-nums"
                data-test="wallet-reserved"
              >
                <div class="rounded-inner bg-glass px-2.5 py-1.5">
                  <dt class="text-fg-subtle">{{ t('wallets.reserved') }}</dt>
                  <dd class="font-semibold text-fg">{{ money(w.reserved) }}</dd>
                </div>
                <div class="rounded-inner bg-glass px-2.5 py-1.5">
                  <dt class="text-fg-subtle">{{ t('wallets.free') }}</dt>
                  <dd
                    :class="[
                      'font-semibold',
                      w.balance - w.reserved < 0 ? 'text-expense' : 'text-fg',
                    ]"
                  >
                    {{ money(w.balance - w.reserved) }}
                  </dd>
                </div>
              </dl>
            </div>

            <div class="mt-auto border-t border-glass-border pt-4">
              <p class="mb-2 text-xs text-fg-subtle">{{ t('wallets.aliases') }}</p>
              <ul v-if="w.aliases.length" class="flex flex-wrap gap-1.5">
                <li
                  v-for="a in w.aliases"
                  :key="a"
                  class="max-w-full truncate rounded-full border border-glass-border bg-glass-strong px-2.5 py-1 text-xs text-fg-muted"
                >
                  {{ a }}
                </li>
              </ul>
              <p v-else class="text-sm text-fg-muted">{{ t('wallets.noAliases') }}</p>
            </div>
          </GlassCard>
        </li>
      </ul>

      <GlassCard
        v-if="!list.isPending.value && wallets.length > 0"
        as="section"
        padding="none"
        class="p-4 md:p-5"
        aria-labelledby="transfer-history-title"
      >
        <h2
          id="transfer-history-title"
          class="mb-3 font-sans text-base font-semibold tracking-normal text-fg"
        >
          {{ t('transfers.historyTitle') }}
        </h2>
        <Skeleton v-if="transfers.isPending.value" class="h-16 w-full" />
        <p v-else-if="transfers.isError.value" class="text-sm text-expense">
          {{ t('transfers.loadFailed') }}
        </p>
        <p
          v-else-if="(transfers.data.value ?? []).length === 0"
          class="text-sm text-fg-muted"
          data-test="transfer-empty"
        >
          {{ t('transfers.historyEmpty') }}
        </p>
        <ul v-else class="-mx-1 flex flex-col divide-y divide-glass-border">
          <li
            v-for="tr in transfers.data.value"
            :key="tr.id"
            data-test="transfer-row"
            class="flex items-center gap-3 px-1 py-3"
          >
            <span
              class="grid size-10 shrink-0 place-items-center rounded-control bg-glass-strong text-fg-muted"
              aria-hidden="true"
            >
              <ArrowLeftRight :size="18" :stroke-width="1.75" />
            </span>
            <div class="min-w-0 flex-1">
              <p class="flex flex-wrap items-center gap-x-1.5 text-[15px] font-medium text-fg">
                <span class="[overflow-wrap:anywhere]">{{ tr.from_wallet.name }}</span>
                <ArrowRight
                  :size="14"
                  :stroke-width="2"
                  class="shrink-0 text-fg-subtle"
                  aria-hidden="true"
                />
                <span class="[overflow-wrap:anywhere]">{{ tr.to_wallet.name }}</span>
              </p>
              <p class="font-semibold text-fg tabular-nums sm:hidden">{{ money(tr.amount) }}</p>
              <p class="text-xs text-fg-subtle [overflow-wrap:anywhere]">
                {{ formatDate(tr.occurred_on) }}
                <template v-if="tr.fee > 0">
                  · {{ t('transfers.fee', { amount: money(tr.fee) }) }}</template
                >
                <template v-if="tr.note"> · {{ tr.note }}</template>
              </p>
            </div>
            <p class="hidden shrink-0 font-semibold text-fg tabular-nums sm:block">
              {{ money(tr.amount) }}
            </p>
            <div class="-mr-1.5 flex shrink-0">
              <button
                type="button"
                class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                :aria-label="
                  t('transfers.editAria', { from: tr.from_wallet.name, to: tr.to_wallet.name })
                "
                aria-haspopup="dialog"
                @click="openTransfer(tr)"
              >
                <Pencil :size="18" :stroke-width="1.75" aria-hidden="true" />
              </button>
              <button
                type="button"
                class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
                :aria-label="
                  t('transfers.deleteAria', { from: tr.from_wallet.name, to: tr.to_wallet.name })
                "
                aria-haspopup="dialog"
                @click="pendingTransferDelete = tr"
              >
                <Trash2 :size="18" :stroke-width="1.75" aria-hidden="true" />
              </button>
            </div>
          </li>
        </ul>
      </GlassCard>
    </template>

    <TransferFormModal
      :open="transferOpen"
      :wallets="wallets"
      :initial="editingTransfer ?? undefined"
      :error="transferError"
      :submitting="transferSubmitting"
      @submit="onTransferSubmit"
      @close="transferOpen = false"
    />

    <ConfirmDialog
      :open="pendingTransferDelete != null"
      :title="t('transfers.deleteTitle')"
      :message="t('transfers.deleteMessage')"
      :loading="removeTransfer.isPending.value"
      @confirm="confirmTransferDelete"
      @cancel="pendingTransferDelete = null"
    />

    <WalletFormModal
      :open="formOpen"
      :initial="editing ?? undefined"
      :error="formError"
      :submitting="submitting"
      @submit="onSubmit"
      @close="formOpen = false"
    />

    <ConfirmDialog
      :open="pendingDelete != null"
      :title="t('wallets.deleteTitle')"
      :message="t('wallets.deleteMessage')"
      :loading="remove.isPending.value"
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />
  </div>
</template>
