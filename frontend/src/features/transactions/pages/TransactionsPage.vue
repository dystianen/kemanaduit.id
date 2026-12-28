<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import {
  CloudOff,
  FileSpreadsheet,
  FileUp,
  ListFilter,
  Plus,
  ReceiptText,
  Search,
  SearchX,
  X,
} from 'lucide-vue-next'
import { computed, onBeforeUnmount, ref, useTemplateRef, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAppConfig } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { useCategories } from '@/features/categories/api'
import { useMembers } from '@/features/groups/api'
import {
  useDeleteTransfer,
  useTransferHistory,
  useUpdateTransfer,
  useWallets,
} from '@/features/wallets/api'
import TransferFormModal from '@/features/wallets/components/TransferFormModal.vue'
import { ApiError } from '@/shared/api/client'
import type { Transfer, TransferInput, Tx } from '@/shared/api/types'
import { todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Modal from '@/shared/ui/Modal.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useDeleteTransaction, useRestoreTransaction, useTransactions } from '../api'
import ExportXlsxModal from '../components/ExportXlsxModal.vue'
import ImportModal from '../components/ImportModal.vue'
import TxFilterFields from '../components/TxFilterFields.vue'
import TxList from '../components/TxList.vue'
import QuickEntryBar from '../components/QuickEntryBar.vue'
import { useTxComposer } from '../composer'
import {
  activeFilterCount,
  emptyFilters,
  filtersFromQuery,
  filtersToQuery,
  toApiFilter,
  type TxFilters,
} from '../filters'

const PAGE_SIZE = 50

const session = useSessionStore()
const route = useRoute()
const router = useRouter()
const toast = useToast()
const composer = useTxComposer()
const { t } = useI18n()

const gid = computed(() => session.activeGroup?.id)
const shared = computed(() => session.activeGroup != null && !session.activeGroup.is_personal)

const categories = useCategories(gid)
const wallets = useWallets(gid)
const members = useMembers(() => (shared.value ? gid.value : null))

// ---- Filters <-> URL -------------------------------------------------------------------------
const filters = ref<TxFilters>(filtersFromQuery(route.query))
const search = ref(filters.value.q)
const sameQuery = (a: object, b: object) => JSON.stringify(a) === JSON.stringify(b)

let searchTimer: ReturnType<typeof setTimeout> | undefined
watch(search, (q) => {
  clearTimeout(searchTimer)
  searchTimer = setTimeout(() => (filters.value = { ...filters.value, q }), 300)
})
onBeforeUnmount(() => clearTimeout(searchTimer))

watch(filters, (f) => {
  const query = filtersToQuery(f)
  if (!sameQuery(query, filtersToQuery(filtersFromQuery(route.query))))
    void router.replace({ query })
})
// Back/forward or a nav link to the bare page: the URL wins.
watch(
  () => route.query,
  (q) => {
    if (route.name !== 'transactions') return
    const fromUrl = filtersFromQuery(q)
    if (sameQuery(filtersToQuery(fromUrl), filtersToQuery(filters.value))) return
    filters.value = fromUrl
    search.value = fromUrl.q
  },
)
// Ids of another group's categories/wallets/members match nothing there.
watch(gid, (now, before) => {
  if (before == null || now === before) return
  filters.value = { ...filters.value, category_id: null, wallet_id: null, created_by: null }
})

const filterCount = computed(() => activeFilterCount(filters.value))
const hasFilters = computed(() => filterCount.value > 0 || filters.value.q.trim() !== '')
function clearFilters() {
  clearTimeout(searchTimer)
  search.value = ''
  filters.value = emptyFilters()
}
const sheetOpen = ref(false)

// ---- Export / import -------------------------------------------------------------------------
const exportOpen = ref(false)
const importOpen = ref(false)
const config = useAppConfig()
const startDay = computed(() => session.me?.period_start_day ?? 1)
const today = computed(() => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta')))

// ---- List + infinite scroll ------------------------------------------------------------------
const list = useTransactions(gid, () => ({ ...toApiFilter(filters.value), limit: PAGE_SIZE }))
const items = computed(() => list.data.value?.pages.flatMap((p) => p.items) ?? [])
const loadingFirst = computed(() => list.isPending.value)

// ---- Transfers in the history ----------------------------------------------------------------
// Shown when only a date range / wallet is filtered (a transfer has no category, type or author
// filterable here). With more pages to load, only transfers within the loaded days are shown.
const showTransfers = computed(() => {
  const f = filters.value
  return f.kind == null && f.category_id == null && f.created_by == null && f.q.trim() === ''
})
const transferList = useTransferHistory(
  gid,
  () => ({ from: filters.value.from, to: filters.value.to }),
  showTransfers,
)
const transfers = computed<Transfer[]>(() => {
  if (!showTransfers.value) return []
  const w = filters.value.wallet_id
  let all = (transferList.data.value ?? []).filter(
    (tr) => w == null || tr.from_wallet.id === w || tr.to_wallet.id === w,
  )
  const oldest = items.value[items.value.length - 1]?.occurred_on
  if (list.hasNextPage.value && oldest) all = all.filter((tr) => tr.occurred_on >= oldest)
  return all
})
const empty = computed(() => items.value.length === 0 && transfers.value.length === 0)

const updateTransfer = useUpdateTransfer(gid)
const removeTransfer = useDeleteTransfer(gid)
const editingTransfer = ref<Transfer | null>(null)
const transferError = ref<string | null>(null)
const pendingTransferDelete = ref<Transfer | null>(null)
function openTransfer(tr: Transfer) {
  transferError.value = null
  editingTransfer.value = tr
}
async function onTransferSubmit(input: TransferInput) {
  const tr = editingTransfer.value
  if (!tr) return
  transferError.value = null
  try {
    await updateTransfer.mutateAsync({ id: tr.id, input })
    editingTransfer.value = null
    toast.success(t('transfers.saved'))
  } catch (e) {
    transferError.value = e instanceof ApiError ? e.message : t('transfers.saveFailed')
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

function loadMore() {
  if (list.hasNextPage.value && !list.isFetchingNextPage.value) void list.fetchNextPage()
}

const sentinel = useTemplateRef<HTMLElement>('sentinel')
let observer: IntersectionObserver | null = null
watch(
  sentinel,
  (el) => {
    observer?.disconnect()
    observer = null
    if (!el || typeof IntersectionObserver === 'undefined') return
    observer = new IntersectionObserver(
      (entries) => entries.some((e) => e.isIntersecting) && loadMore(),
      {
        rootMargin: '600px 0px',
      },
    )
    observer.observe(el)
  },
  { flush: 'post' },
)
onBeforeUnmount(() => observer?.disconnect())

// ---- Delete ----------------------------------------------------------------------------------
const remove = useDeleteTransaction(gid)
const restore = useRestoreTransaction(gid)
const pendingDelete = ref<Tx | null>(null)
async function undoDelete(id: number) {
  try {
    await restore.mutateAsync(id)
    toast.success(t('transactions.restored'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('transactions.restoreFailed'))
  }
}
async function confirmDelete() {
  const tx = pendingDelete.value
  if (!tx) return
  try {
    await remove.mutateAsync(tx.id)
    pendingDelete.value = null
    toast.successWithAction(t('transactions.deleted'), {
      label: t('common.undo'),
      run: () => void undoDelete(tx.id),
    })
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('transactions.deleteFailed'))
  }
}

const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : t('errors.checkConnection')
</script>

<template>
  <div class="stagger flex flex-col gap-5">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="text-[15px] text-fg-muted">{{ t('transactions.intro') }}</p>
      <div class="hidden items-center gap-3 md:flex">
        <AppButton
          variant="ghost"
          aria-haspopup="dialog"
          data-test="import-open"
          @click="importOpen = true"
        >
          <FileUp :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('import.open') }}
        </AppButton>
        <AppButton variant="ghost" aria-haspopup="dialog" @click="exportOpen = true">
          <FileSpreadsheet :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('transactions.export') }}
        </AppButton>
        <AppButton variant="accent" aria-haspopup="dialog" @click="composer.openNew()">
          <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('transactions.add') }}
        </AppButton>
      </div>
    </div>

    <QuickEntryBar />

    <GlassCard padding="sm" class="flex flex-col gap-4">
      <!-- Mobile: search gets the full width; filter, import and export sit on their own row. -->
      <div class="flex flex-col gap-3 md:flex-row md:items-end">
        <div class="min-w-0 flex-1">
          <AppInput
            v-model="search"
            type="search"
            :placeholder="t('transactions.searchPlaceholder')"
            :aria-label="t('transactions.searchAria')"
            enterkeyhint="search"
            autocomplete="off"
          >
            <template #suffix>
              <Search
                class="shrink-0 text-fg-subtle"
                :size="18"
                :stroke-width="1.75"
                aria-hidden="true"
              />
            </template>
          </AppInput>
        </div>
        <div class="flex items-center justify-between gap-2 md:hidden">
          <AppButton
            variant="ghost"
            aria-haspopup="dialog"
            :aria-label="
              filterCount
                ? t('transactions.filterActiveAria', { n: filterCount })
                : t('transactions.filter')
            "
            @click="sheetOpen = true"
          >
            <ListFilter :size="18" :stroke-width="1.75" aria-hidden="true" />
            {{ t('transactions.filter') }}
            <span
              v-if="filterCount"
              class="grid size-6 place-items-center rounded-full bg-accent text-xs font-bold text-on-accent tabular-nums"
              aria-hidden="true"
            >
              {{ filterCount }}
            </span>
          </AppButton>
          <div class="flex gap-2">
            <button
              type="button"
              class="glass grid size-12 shrink-0 place-items-center rounded-full text-fg transition-colors hover:border-fg/20 hover:bg-glass-strong"
              aria-haspopup="dialog"
              :aria-label="t('import.open')"
              :title="t('import.open')"
              @click="importOpen = true"
            >
              <FileUp :size="18" :stroke-width="1.75" aria-hidden="true" />
            </button>
            <button
              type="button"
              class="glass grid size-12 shrink-0 place-items-center rounded-full text-fg transition-colors hover:border-fg/20 hover:bg-glass-strong"
              aria-haspopup="dialog"
              :aria-label="t('transactions.export')"
              :title="t('transactions.export')"
              @click="exportOpen = true"
            >
              <FileSpreadsheet :size="18" :stroke-width="1.75" aria-hidden="true" />
            </button>
          </div>
        </div>
      </div>

      <div class="hidden md:block">
        <div :class="['grid gap-3 md:grid-cols-3', shared ? 'xl:grid-cols-6' : 'lg:grid-cols-5']">
          <TxFilterFields
            v-model="filters"
            :categories="categories.data.value ?? []"
            :wallets="wallets.data.value ?? []"
            :members="shared ? (members.data.value ?? []) : []"
          />
        </div>
      </div>

      <div v-if="hasFilters" class="-mt-1 flex flex-wrap items-center gap-2 text-sm text-fg-muted">
        <span v-if="filterCount" class="hidden md:inline">{{
          t('transactions.activeFilters', filterCount)
        }}</span>
        <button
          type="button"
          class="-mx-2 inline-flex h-11 items-center gap-1.5 rounded-full px-3 font-semibold text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
          @click="clearFilters"
        >
          <X :size="16" :stroke-width="1.75" aria-hidden="true" />
          {{ t('transactions.clearFilters') }}
        </button>
      </div>
    </GlassCard>

    <EmptyState
      v-if="list.isError.value && items.length === 0"
      :title="t('transactions.loadFailed')"
      :description="errorMessage(list.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="list.isFetching.value" @click="list.refetch()">{{
        t('common.retry')
      }}</AppButton>
    </EmptyState>

    <div v-else-if="loadingFirst" class="flex flex-col gap-2" aria-busy="true">
      <Skeleton class="mb-1 h-4 w-28" />
      <Skeleton v-for="i in 6" :key="i" rounded="inner" class="h-[70px]" />
    </div>

    <EmptyState
      v-else-if="empty && hasFilters"
      :title="t('transactions.noMatch')"
      :description="t('transactions.noMatchDesc')"
      :icon="SearchX"
    >
      <AppButton variant="ghost" @click="clearFilters">{{
        t('transactions.clearFilters')
      }}</AppButton>
    </EmptyState>

    <EmptyState
      v-else-if="empty"
      :title="t('transactions.emptyTitle')"
      :description="t('transactions.emptyDesc')"
      :icon="ReceiptText"
    >
      <AppButton variant="accent" aria-haspopup="dialog" @click="composer.openNew()">
        <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
        {{ t('transactions.add') }}
      </AppButton>
    </EmptyState>

    <template v-else>
      <TxList
        :items="items"
        :transfers="transfers"
        @edit="composer.openEdit"
        @delete="pendingDelete = $event"
        @edit-transfer="openTransfer"
        @delete-transfer="pendingTransferDelete = $event"
      />
      <div ref="sentinel" class="flex justify-center">
        <AppButton
          v-if="list.hasNextPage.value"
          variant="ghost"
          :loading="list.isFetchingNextPage.value"
          @click="loadMore"
        >
          {{ t('transactions.loadMore') }}
        </AppButton>
        <p v-else-if="items.length > PAGE_SIZE" class="py-2 text-sm text-fg-subtle">
          {{ t('transactions.allShown') }}
        </p>
      </div>
    </template>

    <Modal
      :open="sheetOpen"
      :title="t('transactions.filter')"
      :description="t('transactions.filterDesc')"
      @close="sheetOpen = false"
    >
      <div class="flex flex-col gap-4">
        <TxFilterFields
          v-model="filters"
          :categories="categories.data.value ?? []"
          :wallets="wallets.data.value ?? []"
          :members="shared ? (members.data.value ?? []) : []"
        />
      </div>
      <template #footer>
        <AppButton variant="ghost" :disabled="filterCount === 0" @click="clearFilters">
          {{ t('transactions.clearFilters') }}
        </AppButton>
        <AppButton variant="primary" @click="sheetOpen = false">{{
          t('transactions.showResults')
        }}</AppButton>
      </template>
    </Modal>

    <ImportModal
      :open="importOpen"
      :gid="gid"
      :categories="categories.data.value ?? []"
      :wallets="wallets.data.value ?? []"
      :today="today"
      :scan-enabled="config.data.value?.receipt_scan === true"
      @close="importOpen = false"
    />

    <TransferFormModal
      :open="editingTransfer != null"
      :wallets="wallets.data.value ?? []"
      :initial="editingTransfer ?? undefined"
      :error="transferError"
      :submitting="updateTransfer.isPending.value"
      @submit="onTransferSubmit"
      @close="editingTransfer = null"
    />
    <ConfirmDialog
      :open="pendingTransferDelete != null"
      :title="t('transfers.deleteTitle')"
      :message="t('transfers.deleteMessage')"
      :loading="removeTransfer.isPending.value"
      @confirm="confirmTransferDelete"
      @cancel="pendingTransferDelete = null"
    />

    <ExportXlsxModal
      :open="exportOpen"
      :gid="gid"
      :filters="filters"
      :today="today"
      :start-day="startDay"
      :categories="categories.data.value ?? []"
      :wallets="wallets.data.value ?? []"
      :members="shared ? (members.data.value ?? []) : []"
      :count="list.data.value ? items.length : null"
      :count-is-lower-bound="list.hasNextPage.value"
      @close="exportOpen = false"
    />

    <ConfirmDialog
      :open="pendingDelete != null"
      :title="t('transactions.deleteTitle')"
      :message="t('transactions.deleteMessage')"
      :loading="remove.isPending.value"
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />
  </div>
</template>
