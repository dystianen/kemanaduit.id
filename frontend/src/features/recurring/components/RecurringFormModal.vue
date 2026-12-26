<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type {
  Category,
  Frequency,
  Recurring,
  RecurringInput,
  TxKind,
  Wallet,
} from '@/shared/api/types'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import SegmentedToggle from '@/shared/ui/SegmentedToggle.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    initial?: Recurring
    categories: Category[]
    wallets: Wallet[]
    /** `YYYY-MM-DD`, the default first due date. */
    today: string
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, error: null, submitting: false },
)
const emit = defineEmits<{ submit: [input: RecurringInput]; close: [] }>()
const { t } = useI18n()
const formId = useId()

const MAX = 1_000_000_000_000
const kind = ref<TxKind>('expense')
const note = ref('')
const categoryId = ref<number | null>(null)
const walletId = ref<number | null>(null)
const frequency = ref<Frequency>('monthly')
const nextOn = ref('')
const auto = ref<'auto' | 'remind'>('auto')
const remindBefore = ref<number>(1)
/** Installment plan: total payments and the number of the next one. */
const isPlan = ref(false)
const planTotal = ref('')
const planNext = ref('1')
const planError = ref<string | null>(null)
const noteError = ref<string | null>(null)
const amountError = ref<string | null>(null)
const dateError = ref<string | null>(null)
const amount = useRupiahInput({ onChange: () => (amountError.value = null) })

const kindOptions = computed(() => [
  { value: 'expense' as const, label: t('common.expense') },
  { value: 'income' as const, label: t('common.income') },
])
const freqOptions = computed(() => [
  { value: 'weekly' as const, label: t('recurring.freq.weekly') },
  { value: 'monthly' as const, label: t('recurring.freq.monthly') },
  { value: 'yearly' as const, label: t('recurring.freq.yearly') },
])
const modeOptions = computed(() => [
  { value: 'auto' as const, label: t('recurring.form.auto') },
  { value: 'remind' as const, label: t('recurring.form.remind') },
])
const remindOptions = computed(() =>
  [0, 1, 2, 3, 7].map((n) => ({
    value: n,
    label: n === 0 ? t('recurring.form.noHeadsUp') : t('recurring.form.daysBefore', { n }, n),
  })),
)
const categoryOptions = computed(() =>
  props.categories
    .filter((c) => c.kind === kind.value)
    .map((c) => ({ value: c.id, label: `${c.icon} ${c.name}` })),
)
const walletOptions = computed(() =>
  props.wallets.filter((w) => !w.is_default).map((w) => ({ value: w.id, label: w.name })),
)
const mainWallet = computed(() => props.wallets.find((w) => w.is_default)?.name ?? '')

function reset() {
  const r = props.initial
  kind.value = r?.kind ?? 'expense'
  note.value = r?.note ?? ''
  categoryId.value = r?.category?.id ?? null
  walletId.value = r?.wallet?.id ?? null
  frequency.value = r?.frequency ?? 'monthly'
  nextOn.value = r?.next_on ?? props.today
  auto.value = r && !r.auto_record ? 'remind' : 'auto'
  remindBefore.value = r?.remind_before ?? 1
  isPlan.value = r?.installments != null
  planTotal.value = r?.installments != null ? String(r.installments) : ''
  planNext.value = String(Math.min((r?.installments_paid ?? 0) + 1, r?.installments ?? 600))
  planError.value = null
  amount.setValue(r?.amount ?? null)
  noteError.value = null
  amountError.value = null
  dateError.value = null
}
watch(
  () => props.open,
  (o) => o && reset(),
  { immediate: true },
)
watch(note, () => (noteError.value = null))
watch(nextOn, () => (dateError.value = null))
watch([planTotal, planNext], () => (planError.value = null))
// A new installment plan is usually paid by hand: remind with a "pay" button.
watch(isPlan, (on) => {
  if (on && !props.initial) auto.value = 'remind'
})
watch(kind, () => {
  if (!categoryOptions.value.some((o) => o.value === categoryId.value)) categoryId.value = null
})

function onSubmit() {
  const n = note.value.trim()
  const a = amount.value()
  noteError.value = n && [...n].length <= 200 ? null : t('recurring.form.noteRequired')
  amountError.value = a != null && a > 0 && a <= MAX ? null : t('recurring.form.amountInvalid')
  dateError.value = nextOn.value ? null : t('recurring.form.dateRequired')
  const plan = isPlan.value && kind.value === 'expense'
  const total = Number(planTotal.value)
  const next = Number(planNext.value)
  // Payments recorded here count too: the "next" number is shown, not edited from scratch.
  const recorded = props.initial
    ? props.initial.installments_paid - props.initial.installments_before
    : 0
  const before = next - 1 - recorded
  planError.value =
    !plan ||
    (Number.isInteger(total) &&
      Number.isInteger(next) &&
      total >= 1 &&
      total <= 600 &&
      next >= 1 &&
      next <= total &&
      before >= 0)
      ? null
      : t('recurring.form.planInvalid')
  if (noteError.value || amountError.value || dateError.value || planError.value || a == null)
    return
  emit('submit', {
    kind: kind.value,
    amount: a,
    note: n,
    category_id: categoryId.value,
    wallet_id: walletId.value,
    frequency: frequency.value,
    next_on: nextOn.value,
    auto_record: auto.value === 'auto',
    remind_before: remindBefore.value,
    active: props.initial?.active ?? true,
    installments: plan ? total : null,
    installments_before: plan ? before : 0,
  })
}
</script>

<template>
  <Modal
    :open="open"
    :title="initial ? t('recurring.edit') : t('recurring.add')"
    @close="emit('close')"
  >
    <form
      :id="formId"
      data-test="recurring-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <SegmentedToggle v-model="kind" :label="t('recurring.form.kind')" :options="kindOptions" />
      <AppInput
        v-model="note"
        :label="t('recurring.form.note')"
        data-test="recurring-note"
        :placeholder="
          kind === 'income' ? t('recurring.form.notePhIncome') : t('recurring.form.notePh')
        "
        maxlength="200"
        autocomplete="off"
        data-autofocus
        :error="noteError"
      />
      <AppInput
        v-model="amount.model.value"
        :label="t('common.amount')"
        prefix="Rp"
        data-test="recurring-amount"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="font-display text-lg font-semibold tabular-nums"
        :error="amountError"
        @input.capture="amount.onInput"
      />
      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <AppSelect
          v-model="categoryId"
          :label="t('common.category')"
          data-test="recurring-category"
          :placeholder="t('common.noCategory')"
          :options="categoryOptions"
        />
        <AppSelect
          v-model="walletId"
          :label="t('common.wallet')"
          data-test="recurring-wallet"
          :placeholder="mainWallet"
          :options="walletOptions"
        />
      </div>
      <SegmentedToggle
        v-model="frequency"
        :label="t('recurring.form.frequency')"
        :options="freqOptions"
      />
      <AppInput
        v-model="nextOn"
        :label="t('recurring.form.nextOn')"
        type="date"
        data-test="recurring-next"
        :hint="t(`recurring.form.nextHint.${frequency}`)"
        :error="dateError"
      />
      <div v-if="kind === 'expense'" class="flex flex-col gap-3">
        <label class="inline-flex cursor-pointer items-center gap-2 text-sm text-fg">
          <input
            v-model="isPlan"
            type="checkbox"
            data-test="recurring-plan"
            class="size-4 accent-accent"
          />
          {{ t('recurring.form.plan') }}
        </label>
        <div v-if="isPlan" class="grid grid-cols-2 gap-4">
          <AppInput
            v-model="planTotal"
            :label="t('recurring.form.planTotal')"
            data-test="recurring-plan-total"
            type="number"
            inputmode="numeric"
            min="1"
            max="600"
            placeholder="12"
            :error="planError"
          />
          <AppInput
            v-model="planNext"
            :label="t('recurring.form.planNext')"
            data-test="recurring-plan-next"
            type="number"
            inputmode="numeric"
            min="1"
            max="600"
            :hint="t('recurring.form.planNextHint')"
          />
        </div>
      </div>
      <SegmentedToggle v-model="auto" :label="t('recurring.form.mode')" :options="modeOptions" />
      <AppSelect
        v-model="remindBefore"
        :label="t('recurring.form.headsUp')"
        data-test="recurring-remind"
        :options="remindOptions"
        :hint="t('recurring.form.headsUpHint')"
      />
      <FormAlert v-if="error" :message="error" />
    </form>
    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton variant="primary" type="submit" :form="formId" :loading="submitting">
        {{ t('common.save') }}
      </AppButton>
    </template>
  </Modal>
</template>
