<script setup lang="ts">
import { CloudOff, Pencil, Plus, Star, Trash2, WalletCards } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { Wallet, WalletInput } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useCreateWallet, useDeleteWallet, useUpdateWallet, useWallets } from '../api'
import WalletFormModal from '../components/WalletFormModal.vue'
import { walletIcons, walletKinds } from '../kinds'

const session = useSessionStore()
const toast = useToast()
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
    toast.success('Kantong disimpan.')
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Gagal menyimpan kantong. Coba lagi.'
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
    toast.success('Kantong dihapus.')
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Gagal menghapus kantong. Coba lagi.')
  }
}

// The open form and pending delete refer to the old group's wallets.
watch(gid, (now, before) => {
  if (now === before) return
  formOpen.value = false
  pendingDelete.value = null
})

const money = formatRupiah
const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Periksa koneksi lalu coba lagi.'
</script>

<template>
  <div class="flex flex-col gap-5">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="max-w-xl text-[15px] text-fg-muted">
        Tempat uangmu disimpan. Alias membantu bot mengenali kantong dari pesanmu.
      </p>
      <AppButton variant="accent" aria-haspopup="dialog" @click="openForm(null)">
        <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
        Tambah Kantong
      </AppButton>
    </div>

    <EmptyState
      v-if="list.isError.value"
      title="Gagal memuat kantong"
      :description="errorMessage(list.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="list.isFetching.value" @click="list.refetch()">Coba lagi</AppButton>
    </EmptyState>

    <template v-else>
      <GlassCard
        as="section"
        padding="none"
        strong
        class="relative overflow-hidden p-5 md:p-8"
        aria-labelledby="wallet-total-label"
      >
        <div
          class="pointer-events-none absolute -top-24 -right-16 size-72 rounded-full bg-accent/25 blur-3xl"
          aria-hidden="true"
        />
        <div class="relative flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
          <div class="min-w-0">
            <p id="wallet-total-label" class="text-sm text-fg-muted">Total saldo</p>
            <Skeleton v-if="list.isPending.value" class="mt-2 h-14 w-64 max-w-full" />
            <p
              v-else
              data-test="wallet-total"
              :class="[
                'mt-1 font-display text-[clamp(2.25rem,1.6rem+3vw,3.5rem)] leading-none font-semibold tracking-tight tabular-nums [overflow-wrap:anywhere]',
                total < 0 ? 'text-expense' : 'text-fg',
              ]"
            >
              {{ money(total) }}
            </p>
          </div>
          <p v-if="!list.isPending.value" class="text-sm text-fg-muted tabular-nums">
            {{ wallets.length }} kantong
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
        title="Belum ada kantong."
        description="Tambahkan kantong seperti Tunai, BCA, atau GoPay."
        :icon="WalletCards"
      />

      <ul v-else class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3" aria-label="Daftar kantong">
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
                  {{ walletKinds[w.kind] }}
                  <span
                    v-if="w.is_default"
                    class="inline-flex items-center gap-1 rounded-full bg-accent/15 px-2 py-0.5 font-semibold text-accent"
                  >
                    <Star :size="11" :stroke-width="2" fill="currentColor" aria-hidden="true" />
                    Utama
                  </span>
                </p>
              </div>
              <div class="-mr-1.5 flex shrink-0">
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="`Ubah kantong ${w.name}`"
                  aria-haspopup="dialog"
                  @click="openForm(w)"
                >
                  <Pencil :size="18" :stroke-width="1.75" aria-hidden="true" />
                </button>
                <button
                  v-if="!w.is_default"
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
                  :aria-label="`Hapus kantong ${w.name}`"
                  aria-haspopup="dialog"
                  @click="pendingDelete = w"
                >
                  <Trash2 :size="18" :stroke-width="1.75" aria-hidden="true" />
                </button>
              </div>
            </div>

            <div>
              <p class="text-xs text-fg-subtle">Saldo</p>
              <p
                :class="[
                  'font-display text-[28px] leading-tight font-semibold tabular-nums [overflow-wrap:anywhere]',
                  w.balance < 0 ? 'text-expense' : 'text-fg',
                ]"
              >
                {{ money(w.balance) }}
              </p>
              <p class="mt-0.5 text-xs text-fg-subtle tabular-nums">
                Saldo awal {{ money(w.initial_balance) }}
              </p>
            </div>

            <div class="mt-auto border-t border-glass-border pt-4">
              <p class="mb-2 text-xs text-fg-subtle">Alias untuk bot</p>
              <ul v-if="w.aliases.length" class="flex flex-wrap gap-1.5">
                <li
                  v-for="a in w.aliases"
                  :key="a"
                  class="max-w-full truncate rounded-full border border-glass-border bg-glass-strong px-2.5 py-1 text-xs text-fg-muted"
                >
                  {{ a }}
                </li>
              </ul>
              <p v-else class="text-sm text-fg-muted">Belum ada alias.</p>
            </div>
          </GlassCard>
        </li>
      </ul>
    </template>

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
      title="Hapus kantong?"
      message="Transaksi di kantong ini akan dipindahkan ke kantong utama. Lanjutkan?"
      :loading="remove.isPending.value"
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />
  </div>
</template>
