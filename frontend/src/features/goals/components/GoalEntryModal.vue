<script setup lang="ts">
import { Trash2 } from 'lucide-vue-next'
import { computed, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { ApiError } from '@/shared/api/client'
import type { Goal } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate } from '@/shared/lib/period'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import SegmentedToggle from '@/shared/ui/SegmentedToggle.vue'
import { useToast } from '@/shared/ui/useToast'
import { useWallets } from '@/features/wallets/api'
import { useAddGoalEntry, useDeleteGoalEntry, useGoalEntries } from '../api'

type Mode = 'deposit' | 'withdraw'
const props = defineProps<{ goal: Goal | null; gid: number | undefined }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const toast = useToast()
const formId = useId()

const add = useAddGoalEntry(() => props.gid)
const removeEntry = useDeleteGoalEntry(() => props.gid)
const history = useGoalEntries(
  () => props.gid,
  () => props.goal?.id ?? null,
)

const mode = ref<Mode>('deposit')
const note = ref('')
const amountError = ref<string | null>(null)
const formError = ref<string | null>(null)
const amount = useRupiahInput({ onChange: () => (amountError.value = null) })
// Dedicated savings wallet: the other side of the transfer.
const dedicated = computed(() => props.goal?.wallet_mode === 'dedicated')
const walletList = useWallets(() => (dedicated.value ? props.gid : null))
const otherWallet = ref<number | null>(null)
const otherOptions = computed(() =>
  (walletList.data.value ?? [])
    .filter((w) => w.id !== props.goal?.wallet?.id && w.savings_goal == null)
    .map((w) => ({ value: w.id, label: `${w.name} · ${formatRupiah(w.balance)}` })),
)
watch(
  [() => walletList.data.value, () => props.goal?.id],
  () => {
    const list = walletList.data.value ?? []
    if (otherWallet.value == null || !otherOptions.value.some((o) => o.value === otherWallet.value))
      otherWallet.value = list.find((w) => w.is_default)?.id ?? otherOptions.value[0]?.value ?? null
  },
  { immediate: true },
)

const modes = computed(() => [
  { value: 'deposit' as const, label: t('goals.entry.deposit') },
  { value: 'withdraw' as const, label: t('goals.entry.withdraw') },
])

watch(
  () => props.goal?.id,
  (id) => {
    if (id == null) return
    mode.value = 'deposit'
    note.value = ''
    amount.setValue(null)
    amountError.value = null
    formError.value = null
  },
  { immediate: true },
)

async function onSubmit() {
  const g = props.goal
  const a = amount.value()
  if (!g) return
  if (a == null || a <= 0) {
    amountError.value = t('goals.entry.amountRequired')
    return
  }
  formError.value = null
  try {
    const updated = await add.mutateAsync({
      id: g.id,
      amount: mode.value === 'deposit' ? a : -a,
      note: note.value.trim(),
      wallet_id: dedicated.value ? otherWallet.value : null,
    })
    const reached =
      mode.value === 'deposit' &&
      g.saved_amount < g.target_amount &&
      updated.saved_amount >= updated.target_amount
    toast.success(reached ? t('goals.reached', { name: g.name }) : t('goals.entry.saved'))
    emit('close')
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
  }
}

async function undo(entry: number) {
  const g = props.goal
  if (!g) return
  try {
    await removeEntry.mutateAsync({ id: g.id, entry })
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}
</script>

<template>
  <Modal
    :open="goal != null"
    :title="goal ? `${goal.icon} ${goal.name}` : ''"
    :description="
      goal
        ? t('goals.progress', {
            saved: formatRupiah(goal.saved_amount),
            target: formatRupiah(goal.target_amount),
          })
        : undefined
    "
    @close="emit('close')"
  >
    <form
      :id="formId"
      data-test="goal-entry-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <SegmentedToggle v-model="mode" :label="t('goals.entry.mode')" :options="modes" />
      <AppInput
        v-model="amount.model.value"
        :label="t('common.amount')"
        prefix="Rp"
        data-test="goal-entry-amount"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        data-autofocus
        class="font-display text-lg font-semibold tabular-nums"
        :error="amountError"
        @input.capture="amount.onInput"
      />
      <AppSelect
        v-if="dedicated"
        v-model="otherWallet"
        :label="mode === 'deposit' ? t('goals.entry.fromWallet') : t('goals.entry.toWallet')"
        :hint="t('goals.entry.transferHint', { wallet: goal?.wallet?.name ?? '' })"
        :options="otherOptions"
        data-test="goal-entry-wallet"
      />
      <AppInput
        v-model="note"
        :label="t('goals.entry.note')"
        data-test="goal-entry-note"
        maxlength="200"
        autocomplete="off"
      />
      <FormAlert v-if="formError" :message="formError" />
    </form>

    <section v-if="history.data.value?.length" class="mt-6" aria-labelledby="goal-history">
      <h3 id="goal-history" class="mb-2 text-sm font-semibold text-fg-muted">
        {{ t('goals.entry.history') }}
      </h3>
      <ul class="flex flex-col gap-1.5">
        <li
          v-for="e in history.data.value"
          :key="e.id"
          class="flex items-center gap-3 rounded-inner bg-glass px-3 py-2"
          data-test="goal-entry-row"
        >
          <div class="min-w-0 flex-1">
            <p
              :class="[
                'text-sm font-semibold tabular-nums',
                e.amount > 0 ? 'text-income' : 'text-expense',
              ]"
            >
              {{ e.amount > 0 ? '+' : '−' }}{{ formatRupiah(Math.abs(e.amount)) }}
            </p>
            <p class="truncate text-xs text-fg-subtle">
              {{ formatShortDate(e.created_at.slice(0, 10))
              }}<template v-if="e.note"> · {{ e.note }}</template>
            </p>
          </div>
          <button
            type="button"
            class="grid size-10 shrink-0 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-expense/15 hover:text-expense disabled:opacity-40"
            :aria-label="t('goals.entry.undo')"
            :disabled="removeEntry.isPending.value"
            @click="undo(e.id)"
          >
            <Trash2 :size="16" :stroke-width="1.75" aria-hidden="true" />
          </button>
        </li>
      </ul>
    </section>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton variant="primary" type="submit" :form="formId" :loading="add.isPending.value">
        {{ mode === 'deposit' ? t('goals.entry.deposit') : t('goals.entry.withdraw') }}
      </AppButton>
    </template>
  </Modal>
</template>
