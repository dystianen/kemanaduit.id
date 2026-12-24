<script setup lang="ts">
import { CloudOff, Landmark, Pencil, PiggyBank, Plus, Trash2, WalletCards } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { Goal, GoalInput } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate, fromIsoDate, todayInTimezone } from '@/shared/lib/period'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useWallets } from '@/features/wallets/api'
import { useDeleteGoal, useGoals, useSaveGoal } from '../api'
import GoalEntryModal from '../components/GoalEntryModal.vue'
import GoalFormModal from '../components/GoalFormModal.vue'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)

const list = useGoals(gid)
const walletList = useWallets(gid)
const goals = computed(() => list.data.value ?? [])
const totalSaved = computed(() => goals.value.reduce((s, g) => s + g.saved_amount, 0))

const DAY = 86_400_000
const today = computed(() => todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'))

/** Progress plus, for unfinished goals with a deadline, how much to save per month. */
function view(g: Goal) {
  const pct = Math.round((g.saved_amount / g.target_amount) * 100)
  const left = Math.max(g.target_amount - g.saved_amount, 0)
  let perMonth: number | null = null
  let daysLeft: number | null = null
  if (g.deadline && left > 0) {
    daysLeft = Math.round((fromIsoDate(g.deadline).getTime() - today.value.getTime()) / DAY)
    if (daysLeft > 0) {
      // Whole months left (at least one), rounded up to a round thousand.
      const months = Math.max(Math.ceil(daysLeft / 30.44), 1)
      perMonth = Math.ceil(left / months / 1000) * 1000
    }
  }
  return { pct, left, done: left === 0, perMonth, daysLeft, width: Math.min(pct, 100) }
}

// ---- Create / edit ---------------------------------------------------------------------------
const save = useSaveGoal(gid)
const formOpen = ref(false)
const editing = ref<Goal | null>(null)
const formError = ref<string | null>(null)
function openForm(g: Goal | null) {
  editing.value = g
  formError.value = null
  formOpen.value = true
}
async function onSubmit(input: GoalInput) {
  formError.value = null
  try {
    await save.mutateAsync({ id: editing.value?.id ?? null, input })
    formOpen.value = false
    toast.success(t('goals.saved'))
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
  }
}

// ---- Deposit / withdraw -----------------------------------------------------------------------
const entryGoal = ref<Goal | null>(null)
// Keep the open modal's numbers fresh after a change.
watch(goals, (all) => {
  if (entryGoal.value) entryGoal.value = all.find((g) => g.id === entryGoal.value?.id) ?? null
})

// ---- Delete ----------------------------------------------------------------------------------
const remove = useDeleteGoal(gid)
const pendingDelete = ref<Goal | null>(null)
async function confirmDelete() {
  const g = pendingDelete.value
  if (!g) return
  try {
    await remove.mutateAsync(g.id)
    pendingDelete.value = null
    toast.success(t('goals.deleted'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}

watch(gid, (now, before) => {
  if (now === before) return
  formOpen.value = false
  entryGoal.value = null
  pendingDelete.value = null
})

const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : t('errors.checkConnection')
</script>

<template>
  <div class="stagger flex flex-col gap-5">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="max-w-xl text-[15px] text-fg-muted">{{ t('goals.intro') }}</p>
      <AppButton variant="accent" aria-haspopup="dialog" @click="openForm(null)">
        <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
        {{ t('goals.add') }}
      </AppButton>
    </div>

    <EmptyState
      v-if="list.isError.value"
      :title="t('goals.loadFailed')"
      :description="errorMessage(list.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="list.isFetching.value" @click="list.refetch()">{{
        t('common.retry')
      }}</AppButton>
    </EmptyState>

    <template v-else>
      <GlassCard as="section" padding="none" strong class="p-5 md:p-8">
        <p class="text-sm text-fg-muted">{{ t('goals.totalSaved') }}</p>
        <Skeleton v-if="list.isPending.value" class="mt-2 h-14 w-64 max-w-full" />
        <p
          v-else
          data-test="goals-total"
          class="mt-1 font-display text-[clamp(2.25rem,1.6rem+3vw,3.5rem)] leading-none font-semibold tracking-tight text-fg tabular-nums [overflow-wrap:anywhere]"
        >
          <AnimatedAmount :value="totalSaved" />
        </p>
        <p class="mt-3 text-xs text-fg-subtle">{{ t('goals.separateNote') }}</p>
      </GlassCard>

      <div v-if="list.isPending.value" class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        <Skeleton v-for="i in 3" :key="i" rounded="card" class="h-52" />
      </div>

      <EmptyState
        v-else-if="goals.length === 0"
        :title="t('goals.emptyTitle')"
        :description="t('goals.emptyDesc')"
        :icon="PiggyBank"
      />

      <ul v-else class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3" :aria-label="t('nav.goals')">
        <li v-for="g in goals" :key="g.id">
          <GlassCard
            as="article"
            padding="none"
            data-test="goal-card"
            class="flex h-full flex-col gap-4 p-4 md:p-5"
          >
            <div class="flex items-center gap-3">
              <span
                :class="[
                  'grid size-12 shrink-0 place-items-center rounded-control text-2xl leading-none',
                  view(g).done ? 'bg-accent/20' : 'bg-glass-strong',
                ]"
                aria-hidden="true"
                >{{ g.icon }}</span
              >
              <div class="min-w-0 flex-1">
                <h3 class="truncate font-sans text-base font-semibold tracking-normal text-fg">
                  {{ g.name }}
                </h3>
                <p class="text-xs text-fg-subtle">
                  <template v-if="view(g).done">{{ t('goals.done') }}</template>
                  <template v-else-if="g.deadline">
                    {{ t('goals.by', { date: formatShortDate(g.deadline) }) }}
                  </template>
                  <template v-else>{{ t('goals.noDeadline') }}</template>
                </p>
              </div>
              <div class="-mr-1.5 flex shrink-0">
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="t('goals.editAria', { name: g.name })"
                  aria-haspopup="dialog"
                  @click="openForm(g)"
                >
                  <Pencil :size="18" :stroke-width="1.75" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
                  :aria-label="t('goals.deleteAria', { name: g.name })"
                  aria-haspopup="dialog"
                  @click="pendingDelete = g"
                >
                  <Trash2 :size="18" :stroke-width="1.75" aria-hidden="true" />
                </button>
              </div>
            </div>

            <div>
              <div class="flex items-end justify-between gap-2">
                <p class="font-display text-2xl leading-tight font-semibold text-fg tabular-nums">
                  {{ formatRupiah(g.saved_amount) }}
                </p>
                <p class="pb-0.5 text-sm font-semibold text-fg-muted tabular-nums">
                  {{ view(g).pct }}%
                </p>
              </div>
              <p class="text-xs text-fg-subtle tabular-nums">
                {{ t('overview.budgetOf', { amount: formatRupiah(g.target_amount) }) }}
              </p>
              <div
                class="mt-3 h-2 overflow-hidden rounded-full bg-glass-strong"
                role="progressbar"
                :aria-valuenow="view(g).pct"
                aria-valuemin="0"
                aria-valuemax="100"
                :aria-label="t('goals.progressAria', { name: g.name, pct: view(g).pct })"
              >
                <div
                  class="h-full rounded-full bg-accent transition-[width] duration-500"
                  :style="{ width: `${view(g).width}%` }"
                />
              </div>
              <p
                v-if="g.wallet"
                class="mt-2 flex items-center gap-1.5 text-xs text-fg-muted"
                data-test="goal-wallet-line"
              >
                <component
                  :is="g.wallet_mode === 'dedicated' ? Landmark : WalletCards"
                  :size="14"
                  :stroke-width="1.75"
                  class="shrink-0"
                  aria-hidden="true"
                />
                <span class="truncate">{{
                  g.wallet_mode === 'dedicated'
                    ? t('goals.inDedicated', { wallet: g.wallet.name })
                    : t('goals.inEarmark', { wallet: g.wallet.name })
                }}</span>
              </p>
              <p v-if="!view(g).done" class="mt-2 text-xs text-fg-muted" data-test="goal-hint">
                <template v-if="view(g).perMonth">
                  {{ t('goals.perMonth', { amount: formatRupiah(view(g).perMonth ?? 0) }) }}
                </template>
                <template v-else-if="view(g).daysLeft != null && (view(g).daysLeft ?? 0) <= 0">
                  {{ t('goals.overdue', { amount: formatRupiah(view(g).left) }) }}
                </template>
                <template v-else>
                  {{ t('goals.left', { amount: formatRupiah(view(g).left) }) }}
                </template>
              </p>
            </div>

            <AppButton
              class="mt-auto"
              :variant="view(g).done ? 'ghost' : 'primary'"
              aria-haspopup="dialog"
              data-test="goal-deposit"
              @click="entryGoal = g"
            >
              <PiggyBank :size="18" :stroke-width="1.75" aria-hidden="true" />
              {{ t('goals.entry.open') }}
            </AppButton>
          </GlassCard>
        </li>
      </ul>
    </template>

    <GoalFormModal
      :open="formOpen"
      :initial="editing ?? undefined"
      :wallets="walletList.data.value ?? []"
      :error="formError"
      :submitting="save.isPending.value"
      @submit="onSubmit"
      @close="formOpen = false"
    />
    <GoalEntryModal :goal="entryGoal" :gid="gid" @close="entryGoal = null" />
    <ConfirmDialog
      :open="pendingDelete != null"
      :title="t('goals.deleteTitle')"
      :message="t('goals.deleteMessage')"
      :loading="remove.isPending.value"
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />
  </div>
</template>
