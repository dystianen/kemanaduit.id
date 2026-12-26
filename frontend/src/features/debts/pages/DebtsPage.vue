<script setup lang="ts">
import { ChevronDown, CloudOff, HandCoins, Pencil, Plus, Split, Trash2 } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { Debt, DebtDirection, DebtInput } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate, todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useCategories } from '@/features/categories/api'
import { useMembers } from '@/features/groups/api'
import { useWallets } from '@/features/wallets/api'
import type { SplitInput } from '@/shared/api/types'
import { useDebts, useDeleteDebt, useDeleteDebtPayment, useSaveDebt, useSplitBill } from '../api'
import DebtFormModal from '../components/DebtFormModal.vue'
import DebtPayModal from '../components/DebtPayModal.vue'
import SplitBillModal from '../components/SplitBillModal.vue'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)

const list = useDebts(gid)
const items = computed(() => list.data.value?.items ?? [])
const totals = computed(() => list.data.value?.totals ?? { owed_to_you: 0, you_owe: 0 })
const today = computed(() => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta')))

const sections = computed(() =>
  (['lent', 'borrowed'] as const).map((dir) => ({
    dir,
    title: dir === 'lent' ? t('debts.sectionLent') : t('debts.sectionBorrowed'),
    items: items.value.filter((d) => !d.settled && d.direction === dir),
  })),
)
const settled = computed(() => items.value.filter((d) => d.settled))
const showSettled = ref(false)
const isOverdue = (d: Debt) => !d.settled && d.due_on != null && d.due_on < today.value

// ---- Create / edit ---------------------------------------------------------------------------
const save = useSaveDebt(gid)
const formOpen = ref(false)
const editing = ref<Debt | null>(null)
const newDirection = ref<DebtDirection>('lent')
const formError = ref<string | null>(null)
function openForm(d: Debt | null, dir: DebtDirection = 'lent') {
  editing.value = d
  newDirection.value = dir
  formError.value = null
  formOpen.value = true
}
async function onSubmit(input: DebtInput) {
  formError.value = null
  try {
    await save.mutateAsync({ id: editing.value?.id ?? null, input })
    formOpen.value = false
    toast.success(t('debts.saved'))
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
  }
}

// ---- Split bill ------------------------------------------------------------------------------
const categories = useCategories(gid)
const wallets = useWallets(gid)
const shared = computed(() => session.activeGroup != null && !session.activeGroup.is_personal)
const members = useMembers(() => (shared.value ? gid.value : null))
const memberNames = computed(() =>
  (members.data.value ?? []).filter((m) => m.user_id !== session.me?.id).map((m) => m.display_name),
)
const split = useSplitBill(gid)
const splitOpen = ref(false)
const splitError = ref<string | null>(null)
function openSplit() {
  splitError.value = null
  splitOpen.value = true
}
async function onSplit(input: SplitInput) {
  splitError.value = null
  try {
    const r = await split.mutateAsync(input)
    splitOpen.value = false
    toast.success(t('split.saved', { n: r.debts.length }, r.debts.length))
  } catch (e) {
    splitError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
  }
}

// ---- Pay -------------------------------------------------------------------------------------
const paying = ref<Debt | null>(null)
watch(items, (all) => {
  if (paying.value) paying.value = all.find((d) => d.id === paying.value?.id) ?? null
})

// ---- History ---------------------------------------------------------------------------------
const openHistory = ref(new Set<number>())
function toggleHistory(id: number) {
  const next = new Set(openHistory.value)
  if (next.has(id)) next.delete(id)
  else next.add(id)
  openHistory.value = next
}
const undoPay = useDeleteDebtPayment(gid)
async function removePayment(d: Debt, payment: number) {
  try {
    await undoPay.mutateAsync({ id: d.id, payment })
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}

// ---- Delete ----------------------------------------------------------------------------------
const remove = useDeleteDebt(gid)
const pendingDelete = ref<Debt | null>(null)
async function confirmDelete() {
  const d = pendingDelete.value
  if (!d) return
  try {
    await remove.mutateAsync(d.id)
    pendingDelete.value = null
    toast.success(t('debts.deleted'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}

watch(gid, (now, before) => {
  if (now === before) return
  formOpen.value = false
  paying.value = null
  pendingDelete.value = null
})

const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : t('errors.checkConnection')
</script>

<template>
  <div class="stagger flex flex-col gap-5">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="max-w-xl text-[15px] text-fg-muted">{{ t('debts.intro') }}</p>
      <div class="flex flex-wrap items-center gap-3">
        <AppButton variant="ghost" aria-haspopup="dialog" data-test="split-open" @click="openSplit">
          <Split :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('split.open') }}
        </AppButton>
        <AppButton variant="accent" aria-haspopup="dialog" @click="openForm(null)">
          <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
          {{ t('debts.add') }}
        </AppButton>
      </div>
    </div>

    <EmptyState
      v-if="list.isError.value"
      :title="t('debts.loadFailed')"
      :description="errorMessage(list.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="list.isFetching.value" @click="list.refetch()">{{
        t('common.retry')
      }}</AppButton>
    </EmptyState>

    <template v-else>
      <GlassCard as="section" padding="none" strong class="p-5 md:p-8">
        <div class="grid grid-cols-2 gap-4">
          <div class="min-w-0">
            <p class="text-sm text-fg-muted">{{ t('debts.owedToYou') }}</p>
            <Skeleton v-if="list.isPending.value" class="mt-2 h-10 w-40 max-w-full" />
            <p
              v-else
              data-test="debts-owed"
              class="mt-1 font-display text-[clamp(1.5rem,1.1rem+2vw,2.5rem)] leading-none font-semibold text-income tabular-nums [overflow-wrap:anywhere]"
            >
              <AnimatedAmount :value="totals.owed_to_you" />
            </p>
          </div>
          <div class="min-w-0">
            <p class="text-sm text-fg-muted">{{ t('debts.youOwe') }}</p>
            <Skeleton v-if="list.isPending.value" class="mt-2 h-10 w-40 max-w-full" />
            <p
              v-else
              data-test="debts-owe"
              class="mt-1 font-display text-[clamp(1.5rem,1.1rem+2vw,2.5rem)] leading-none font-semibold text-expense tabular-nums [overflow-wrap:anywhere]"
            >
              <AnimatedAmount :value="totals.you_owe" />
            </p>
          </div>
        </div>
        <p class="mt-4 text-xs text-fg-subtle">{{ t('debts.separateNote') }}</p>
      </GlassCard>

      <div v-if="list.isPending.value" class="grid gap-4 lg:grid-cols-2">
        <Skeleton v-for="i in 2" :key="i" rounded="card" class="h-48" />
      </div>

      <EmptyState
        v-else-if="items.length === 0"
        :title="t('debts.emptyTitle')"
        :description="t('debts.emptyDesc')"
        :icon="HandCoins"
      />

      <template v-else>
        <div class="grid items-start gap-4 lg:grid-cols-2">
          <GlassCard
            v-for="s in sections"
            :key="s.dir"
            as="section"
            :aria-label="s.title"
            :data-test="`debts-${s.dir}`"
          >
            <div class="flex items-center justify-between gap-3">
              <h2 class="text-lg text-fg">{{ s.title }}</h2>
              <button
                type="button"
                class="-mr-2 inline-flex h-11 items-center gap-1.5 rounded-full px-3 text-sm font-semibold text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                aria-haspopup="dialog"
                @click="openForm(null, s.dir)"
              >
                <Plus :size="16" :stroke-width="1.75" aria-hidden="true" />
                {{ t('debts.addShort') }}
              </button>
            </div>
            <p v-if="s.items.length === 0" class="mt-3 text-sm text-fg-subtle">
              {{ t('debts.sectionEmpty') }}
            </p>
            <ul v-else class="mt-3 flex flex-col gap-2">
              <li
                v-for="d in s.items"
                :key="d.id"
                class="rounded-inner bg-glass p-3"
                data-test="debt-row"
              >
                <div class="flex items-start gap-3">
                  <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-semibold text-fg">{{ d.person }}</p>
                    <p class="truncate text-xs text-fg-subtle">
                      <template v-if="d.note">{{ d.note }} · </template>
                      <span v-if="d.due_on" :class="isOverdue(d) && 'font-semibold text-expense'">
                        {{
                          isOverdue(d)
                            ? t('debts.overdue', { date: formatShortDate(d.due_on) })
                            : t('debts.due', { date: formatShortDate(d.due_on) })
                        }}
                      </span>
                      <template v-else>{{ formatShortDate(d.created_at.slice(0, 10)) }}</template>
                    </p>
                  </div>
                  <div class="shrink-0 text-right">
                    <p
                      :class="[
                        'text-sm font-semibold tabular-nums',
                        d.direction === 'lent' ? 'text-income' : 'text-expense',
                      ]"
                    >
                      {{ formatRupiah(d.remaining) }}
                    </p>
                  </div>
                </div>
                <div
                  v-if="d.paid_amount > 0"
                  class="mt-2 h-1 overflow-hidden rounded-full bg-glass-strong"
                  aria-hidden="true"
                >
                  <div
                    class="h-full rounded-full bg-accent"
                    :style="{ width: `${Math.round((d.paid_amount / d.amount) * 100)}%` }"
                  />
                </div>
                <p
                  v-if="d.paid_amount > 0"
                  class="mt-1.5 text-xs text-fg-subtle tabular-nums"
                  data-test="debt-paid-of"
                >
                  {{
                    t('debts.paidOf', {
                      paid: formatRupiah(d.paid_amount),
                      total: formatRupiah(d.amount),
                    })
                  }}
                </p>
                <button
                  v-if="d.payments.length"
                  type="button"
                  class="-ml-1 mt-1 inline-flex h-9 items-center gap-1 rounded-full px-1 text-xs font-semibold text-fg-muted transition-colors hover:text-fg"
                  :aria-expanded="openHistory.has(d.id)"
                  :aria-controls="`debt-history-${d.id}`"
                  data-test="debt-history-toggle"
                  @click="toggleHistory(d.id)"
                >
                  {{
                    openHistory.has(d.id)
                      ? t('debts.history.hide')
                      : t('debts.history.show', { n: d.payments.length })
                  }}
                  <ChevronDown
                    :size="14"
                    :stroke-width="2"
                    aria-hidden="true"
                    :class="['transition-transform', openHistory.has(d.id) && 'rotate-180']"
                  />
                </button>
                <ol
                  v-if="openHistory.has(d.id)"
                  :id="`debt-history-${d.id}`"
                  class="mt-1 flex flex-col border-l border-glass-border pl-3"
                  data-test="debt-history"
                >
                  <li class="flex items-center gap-2 py-1.5 text-xs text-fg-subtle">
                    <span class="min-w-0 flex-1 truncate">
                      {{
                        t('debts.history.started', {
                          date: formatShortDate(d.created_at.slice(0, 10)),
                        })
                      }}
                      <template v-if="d.wallet"> · {{ d.wallet.name }}</template>
                    </span>
                    <span class="shrink-0 tabular-nums">{{ formatRupiah(d.amount) }}</span>
                    <span class="size-8 shrink-0" aria-hidden="true" />
                  </li>
                  <li
                    v-for="p in d.payments"
                    :key="p.id"
                    class="flex items-center gap-2 py-0.5 text-xs"
                    data-test="debt-history-row"
                  >
                    <span class="min-w-0 flex-1 truncate text-fg-muted">
                      {{ formatShortDate(p.paid_on) }} ·
                      {{ p.wallet ? p.wallet.name : t('debts.history.noWallet') }}
                    </span>
                    <span
                      :class="[
                        'shrink-0 font-semibold tabular-nums',
                        d.direction === 'lent' ? 'text-income' : 'text-expense',
                      ]"
                    >
                      {{ d.direction === 'lent' ? '+' : '−' }}{{ formatRupiah(p.amount) }}
                    </span>
                    <button
                      type="button"
                      class="grid size-8 shrink-0 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-expense/15 hover:text-expense disabled:opacity-40"
                      :aria-label="t('debts.pay.undo')"
                      :disabled="undoPay.isPending.value"
                      @click="removePayment(d, p.id)"
                    >
                      <Trash2 :size="14" :stroke-width="1.75" aria-hidden="true" />
                    </button>
                  </li>
                </ol>
                <div class="mt-2 flex items-center gap-1">
                  <AppButton
                    size="sm"
                    variant="primary"
                    aria-haspopup="dialog"
                    data-test="debt-pay"
                    @click="paying = d"
                  >
                    {{
                      d.direction === 'lent'
                        ? t('debts.pay.open.lent')
                        : t('debts.pay.open.borrowed')
                    }}
                  </AppButton>
                  <span class="flex-1" />
                  <button
                    type="button"
                    class="grid size-10 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                    :aria-label="t('debts.editAria', { person: d.person })"
                    aria-haspopup="dialog"
                    @click="openForm(d)"
                  >
                    <Pencil :size="16" :stroke-width="1.75" aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    class="grid size-10 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
                    :aria-label="t('debts.deleteAria', { person: d.person })"
                    aria-haspopup="dialog"
                    @click="pendingDelete = d"
                  >
                    <Trash2 :size="16" :stroke-width="1.75" aria-hidden="true" />
                  </button>
                </div>
              </li>
            </ul>
          </GlassCard>
        </div>

        <GlassCard v-if="settled.length" as="section" :aria-label="t('debts.settledTitle')">
          <button
            type="button"
            class="flex h-11 w-full items-center justify-between gap-3 text-left"
            :aria-expanded="showSettled"
            data-test="debts-settled-toggle"
            @click="showSettled = !showSettled"
          >
            <h2 class="text-lg text-fg">
              {{ t('debts.settledTitle') }}
              <span class="text-sm text-fg-subtle tabular-nums">({{ settled.length }})</span>
            </h2>
            <span class="text-sm font-semibold text-fg-muted">
              {{ showSettled ? t('debts.hide') : t('debts.show') }}
            </span>
          </button>
          <ul v-if="showSettled" class="mt-3 flex flex-col gap-2">
            <li
              v-for="d in settled"
              :key="d.id"
              class="flex items-center gap-3 rounded-inner bg-glass px-3 py-2.5"
            >
              <div class="min-w-0 flex-1">
                <p class="truncate text-sm text-fg">
                  {{ d.person }}
                  <span class="text-fg-subtle"
                    >· {{ d.direction === 'lent' ? t('debts.lent') : t('debts.borrowed') }}</span
                  >
                </p>
                <p v-if="d.note" class="truncate text-xs text-fg-subtle">{{ d.note }}</p>
              </div>
              <span class="shrink-0 text-sm text-fg-muted tabular-nums line-through">
                {{ formatRupiah(d.amount) }}
              </span>
              <button
                type="button"
                class="grid size-10 shrink-0 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                :aria-label="t('debts.historyAria', { person: d.person })"
                aria-haspopup="dialog"
                @click="paying = d"
              >
                <HandCoins :size="16" :stroke-width="1.75" aria-hidden="true" />
              </button>
              <button
                type="button"
                class="grid size-10 shrink-0 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
                :aria-label="t('debts.deleteAria', { person: d.person })"
                aria-haspopup="dialog"
                @click="pendingDelete = d"
              >
                <Trash2 :size="16" :stroke-width="1.75" aria-hidden="true" />
              </button>
            </li>
          </ul>
        </GlassCard>
      </template>
    </template>

    <DebtFormModal
      :open="formOpen"
      :wallets="wallets.data.value ?? []"
      :initial="editing ?? undefined"
      :direction="newDirection"
      :error="formError"
      :submitting="save.isPending.value"
      @submit="onSubmit"
      @close="formOpen = false"
    />
    <DebtPayModal
      :debt="paying"
      :gid="gid"
      :wallets="wallets.data.value ?? []"
      :today="today"
      @close="paying = null"
    />
    <SplitBillModal
      :open="splitOpen"
      :categories="categories.data.value ?? []"
      :wallets="wallets.data.value ?? []"
      :members="memberNames"
      :today="today"
      :error="splitError"
      :submitting="split.isPending.value"
      @submit="onSplit"
      @close="splitOpen = false"
    />
    <ConfirmDialog
      :open="pendingDelete != null"
      :title="t('debts.deleteTitle')"
      :message="t('debts.deleteMessage')"
      :loading="remove.isPending.value"
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />
  </div>
</template>
