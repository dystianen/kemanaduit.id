<script setup lang="ts">
import { CloudOff, Pause, Pencil, Play, Plus, Repeat, SkipForward, Trash2 } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { useCategories } from '@/features/categories/api'
import { useWallets } from '@/features/wallets/api'
import { ApiError } from '@/shared/api/client'
import type { Recurring, RecurringInput } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate, todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import {
  toInput,
  useDeleteRecurring,
  useRecordRecurring,
  useRecurring,
  useSaveRecurring,
  useSkipRecurring,
} from '../api'
import { daysBetween, isPaidOff, monthlyAmount, paymentsLeft } from '../lib'
import RecurringFormModal from '../components/RecurringFormModal.vue'

const session = useSessionStore()
const toast = useToast()
const { t, locale } = useI18n()
const gid = computed(() => session.activeGroup?.id)

const list = useRecurring(gid)
const categories = useCategories(gid)
const wallets = useWallets(gid)
const items = computed(() => list.data.value ?? [])
const active = computed(() => items.value.filter((r) => r.active))
const paused = computed(() => items.value.filter((r) => !r.active))
const today = computed(() => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta')))

const monthlyOut = computed(() => monthlyAmount(items.value, 'expense'))
const monthlyIn = computed(() => monthlyAmount(items.value, 'income'))

const WEEKDAYS_ID = ['Senin', 'Selasa', 'Rabu', 'Kamis', 'Jumat', 'Sabtu', 'Minggu']
const WEEKDAYS_EN = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']
function schedule(r: Recurring) {
  if (r.frequency === 'weekly') {
    const names = locale.value === 'en' ? WEEKDAYS_EN : WEEKDAYS_ID
    return t('recurring.sched.weekly', { day: names[(r.day - 1) % 7] })
  }
  if (r.frequency === 'monthly') {
    return r.day >= 31
      ? t('recurring.sched.monthEnd')
      : t('recurring.sched.monthly', { day: r.day })
  }
  const date = new Intl.DateTimeFormat(locale.value === 'en' ? 'en-GB' : 'id-ID', {
    day: 'numeric',
    month: 'short',
  }).format(new Date(2000, (r.month ?? 1) - 1, r.day))
  return t('recurring.sched.yearly', { date })
}
const daysUntil = (iso: string) => daysBetween(today.value, iso)
function nextLabel(r: Recurring) {
  const n = daysUntil(r.next_on)
  if (n < 0) return t('bills.overdue', { n: -n }, -n)
  if (n === 0) return t('recurring.dueToday')
  if (n === 1) return t('recurring.dueTomorrow')
  return t('recurring.dueIn', { n, date: formatShortDate(r.next_on) }, n)
}

// ---- Create / edit ---------------------------------------------------------------------------
const save = useSaveRecurring(gid)
const formOpen = ref(false)
const editing = ref<Recurring | null>(null)
const formError = ref<string | null>(null)
function openForm(r: Recurring | null) {
  editing.value = r
  formError.value = null
  formOpen.value = true
}
async function onSubmit(input: RecurringInput) {
  formError.value = null
  try {
    await save.mutateAsync({ id: editing.value?.id ?? null, input })
    formOpen.value = false
    toast.success(t('recurring.saved'))
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
  }
}
async function togglePause(r: Recurring) {
  try {
    await save.mutateAsync({ id: r.id, input: toInput(r, { active: !r.active }) })
    toast.success(r.active ? t('recurring.pausedToast') : t('recurring.resumedToast'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}

// ---- Record now ------------------------------------------------------------------------------
const record = useRecordRecurring(gid)
const recordingId = ref<number | null>(null)
async function recordNow(r: Recurring) {
  recordingId.value = r.id
  try {
    const res = await record.mutateAsync(r.id)
    toast.success(res.transaction ? t('recurring.recorded') : t('recurring.alreadyRecorded'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  } finally {
    recordingId.value = null
  }
}

// ---- Skip ------------------------------------------------------------------------------------
const skip = useSkipRecurring(gid)
async function skipOne(r: Recurring) {
  try {
    await skip.mutateAsync(r.id)
    toast.success(t('recurring.skipped', { date: formatShortDate(r.next_on) }))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}
/** "Cicilan 4 dari 12 · sisa Rp6.000.000" for an installment plan. */
function planText(r: Recurring) {
  if (r.installments == null) return null
  const left = paymentsLeft(r) ?? 0
  return t('recurring.planProgress', {
    k: Math.min(r.installments_paid, r.installments),
    n: r.installments,
    left: formatRupiah(left * r.amount),
  })
}

// ---- Delete ----------------------------------------------------------------------------------
const remove = useDeleteRecurring(gid)
const pendingDelete = ref<Recurring | null>(null)
async function confirmDelete() {
  const r = pendingDelete.value
  if (!r) return
  try {
    await remove.mutateAsync(r.id)
    pendingDelete.value = null
    toast.success(t('recurring.deleted'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}

watch(gid, (now, before) => {
  if (now === before) return
  formOpen.value = false
  pendingDelete.value = null
})

const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : t('errors.checkConnection')
</script>

<template>
  <div class="stagger flex flex-col gap-5">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="max-w-xl text-[15px] text-fg-muted">{{ t('recurring.intro') }}</p>
      <AppButton
        variant="accent"
        aria-haspopup="dialog"
        data-test="recurring-add"
        @click="openForm(null)"
      >
        <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
        {{ t('recurring.add') }}
      </AppButton>
    </div>

    <EmptyState
      v-if="list.isError.value"
      :title="t('recurring.loadFailed')"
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
            <p class="text-sm text-fg-muted">{{ t('recurring.monthlyOut') }}</p>
            <Skeleton v-if="list.isPending.value" class="mt-2 h-10 w-40 max-w-full" />
            <p
              v-else
              data-test="recurring-out"
              class="mt-1 font-display text-[clamp(1.25rem,0.9rem+2vw,2.5rem)] leading-none font-semibold text-expense tabular-nums [overflow-wrap:anywhere]"
            >
              <AnimatedAmount :value="monthlyOut" />
            </p>
          </div>
          <div class="min-w-0">
            <p class="text-sm text-fg-muted">{{ t('recurring.monthlyIn') }}</p>
            <Skeleton v-if="list.isPending.value" class="mt-2 h-10 w-40 max-w-full" />
            <p
              v-else
              data-test="recurring-in"
              class="mt-1 font-display text-[clamp(1.25rem,0.9rem+2vw,2.5rem)] leading-none font-semibold text-income tabular-nums [overflow-wrap:anywhere]"
            >
              <AnimatedAmount :value="monthlyIn" />
            </p>
          </div>
        </div>
        <p class="mt-4 text-xs text-fg-subtle">{{ t('recurring.botTip') }}</p>
      </GlassCard>

      <div v-if="list.isPending.value" class="grid gap-3 lg:grid-cols-2">
        <Skeleton v-for="i in 4" :key="i" rounded="card" class="h-28" />
      </div>

      <EmptyState
        v-else-if="items.length === 0"
        :title="t('recurring.emptyTitle')"
        :description="t('recurring.emptyDesc')"
        :icon="Repeat"
      />

      <template v-else>
        <ul class="grid items-start gap-3 lg:grid-cols-2" :aria-label="t('nav.recurring')">
          <li v-for="r in [...active, ...paused]" :key="r.id" data-test="recurring-row">
            <GlassCard padding="none" :class="['p-4', !r.active && 'opacity-60']">
              <div class="flex items-start gap-3">
                <span
                  class="grid size-10 shrink-0 place-items-center rounded-full bg-glass-strong text-lg"
                  aria-hidden="true"
                  >{{ r.category?.icon ?? '🔁' }}</span
                >
                <div class="min-w-0 flex-1">
                  <p class="text-sm font-semibold break-words text-fg">{{ r.note }}</p>
                  <p class="text-xs text-fg-subtle">
                    {{ schedule(r) }}
                    <template v-if="r.wallet"> · {{ r.wallet.name }}</template>
                    · {{ r.auto_record ? t('recurring.autoShort') : t('recurring.remindShort') }}
                  </p>
                  <span
                    v-if="r.active"
                    :class="[
                      'mt-2 inline-block rounded-full px-2.5 py-1 text-xs font-semibold',
                      daysUntil(r.next_on) < 0
                        ? 'bg-expense/15 text-expense'
                        : daysUntil(r.next_on) <= 1
                          ? 'bg-warn/15 text-warn'
                          : 'bg-glass-strong text-fg-muted',
                    ]"
                    data-test="recurring-next-label"
                    >{{ nextLabel(r) }}</span
                  >
                  <span
                    v-else-if="isPaidOff(r)"
                    class="mt-2 inline-block rounded-full bg-income/15 px-2.5 py-1 text-xs font-semibold text-income"
                    data-test="recurring-paid-off"
                    >{{ t('recurring.paidOff') }}</span
                  >
                  <span
                    v-else
                    class="mt-2 inline-block rounded-full bg-glass-strong px-2.5 py-1 text-xs"
                    >{{ t('recurring.paused') }}</span
                  >
                </div>
                <p
                  :class="[
                    'shrink-0 text-sm font-semibold tabular-nums',
                    r.kind === 'income' ? 'text-income' : 'text-fg',
                  ]"
                >
                  {{ r.kind === 'income' ? '+' : '' }}{{ formatRupiah(r.amount) }}
                </p>
              </div>
              <div v-if="r.installments != null" class="mt-3" data-test="recurring-plan-progress">
                <div
                  class="h-1.5 overflow-hidden rounded-full bg-glass-strong"
                  role="progressbar"
                  :aria-valuenow="Math.min(r.installments_paid, r.installments)"
                  aria-valuemin="0"
                  :aria-valuemax="r.installments"
                  :aria-label="planText(r) ?? undefined"
                >
                  <div
                    class="h-full rounded-full bg-accent transition-[width] duration-500"
                    :style="{
                      width: `${Math.min(100, (r.installments_paid / r.installments) * 100)}%`,
                    }"
                  />
                </div>
                <p class="mt-1.5 text-xs text-fg-muted tabular-nums">{{ planText(r) }}</p>
              </div>
              <div class="mt-3 flex items-center justify-end gap-1">
                <AppButton
                  v-if="r.active"
                  size="sm"
                  variant="primary"
                  class="mr-auto"
                  data-test="recurring-record"
                  :loading="recordingId === r.id"
                  @click="recordNow(r)"
                >
                  {{ r.kind === 'expense' ? t('bills.pay') : t('recurring.recordNow') }}
                </AppButton>
                <button
                  v-if="r.active"
                  type="button"
                  class="grid size-10 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="t('recurring.skipAria', { name: r.note })"
                  :title="t('recurring.skip')"
                  data-test="recurring-skip"
                  @click="skipOne(r)"
                >
                  <SkipForward :size="16" :stroke-width="1.75" aria-hidden="true" />
                </button>
                <button
                  v-if="!isPaidOff(r)"
                  type="button"
                  class="grid size-10 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="
                    r.active
                      ? t('recurring.pauseAria', { name: r.note })
                      : t('recurring.resumeAria', { name: r.note })
                  "
                  data-test="recurring-pause"
                  @click="togglePause(r)"
                >
                  <Pause v-if="r.active" :size="16" :stroke-width="1.75" aria-hidden="true" />
                  <Play v-else :size="16" :stroke-width="1.75" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  class="grid size-10 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="t('recurring.editAria', { name: r.note })"
                  aria-haspopup="dialog"
                  @click="openForm(r)"
                >
                  <Pencil :size="16" :stroke-width="1.75" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  class="grid size-10 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
                  :aria-label="t('recurring.deleteAria', { name: r.note })"
                  aria-haspopup="dialog"
                  @click="pendingDelete = r"
                >
                  <Trash2 :size="16" :stroke-width="1.75" aria-hidden="true" />
                </button>
              </div>
              <p v-if="r.last_recorded_on" class="mt-2 text-xs text-fg-subtle">
                {{ t('recurring.lastRecorded', { date: formatShortDate(r.last_recorded_on) }) }}
              </p>
            </GlassCard>
          </li>
        </ul>
      </template>
    </template>

    <RecurringFormModal
      :open="formOpen"
      :initial="editing ?? undefined"
      :categories="categories.data.value ?? []"
      :wallets="wallets.data.value ?? []"
      :today="today"
      :error="formError"
      :submitting="save.isPending.value"
      @submit="onSubmit"
      @close="formOpen = false"
    />
    <ConfirmDialog
      :open="pendingDelete != null"
      :title="t('recurring.deleteTitle')"
      :message="t('recurring.deleteMessage', { name: pendingDelete?.note ?? '' })"
      :confirm-label="t('common.delete')"
      :loading="remove.isPending.value"
      danger
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />
  </div>
</template>
