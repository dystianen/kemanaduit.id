<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { computed, ref, useId, watch } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import type { Category, ReceiptScan, Tx, TxKind, Wallet } from '@/shared/api/types'
import { todayInTimezone, toIsoDate } from '@/shared/lib/period'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import KindToggle from '@/shared/ui/KindToggle.vue'
import Modal from '@/shared/ui/Modal.vue'
import type { TxFormPayload } from '../patch'
import ReceiptScanButton from './ReceiptScanButton.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    initial?: Tx
    categories: Category[]
    wallets: Wallet[]
    /** Server-side error (e.g. a 422 message) shown inside the form. */
    error?: string | null
    submitting?: boolean
    /** Offer "Scan a receipt" (server has scanning configured); new entries only. */
    scan?: boolean
    /** Prefill for a new entry (what quick entry had read). */
    draft?: Partial<TxFormPayload> | null
  }>(),
  { initial: undefined, error: null, submitting: false, scan: false, draft: null },
)
const emit = defineEmits<{ submit: [payload: TxFormPayload]; close: [] }>()

const MAX_AMOUNT = 1_000_000_000_000
const NOTE_MAX = 200

const session = useSessionStore()
const { t } = useI18n()
const formId = useId()

const kind = ref<TxKind>('expense')
const categoryId = ref<number | null>(null)
const walletId = ref<number | null>(null)
const date = ref('')
const note = ref('')
const amountError = ref<string | null>(null)
const amount = useRupiahInput({ onChange: () => (amountError.value = null) })
const dateError = ref<string | null>(null)
const walletError = ref<string | null>(null)
/** Merchant of the receipt that filled the form (shows a "check it" note). */
const scannedFrom = ref<string | null>(null)
const canScan = computed(() => props.scan && !props.initial)

function applyScan(r: ReceiptScan) {
  const d = r.draft
  if (!d) return
  kind.value = 'expense'
  amount.setValue(d.amount)
  note.value = d.note
  date.value = d.occurred_on
  categoryId.value =
    d.category_id != null && props.categories.some((c) => c.id === d.category_id)
      ? d.category_id
      : null
  scannedFrom.value = r.merchant ?? d.note
  amountError.value = null
  dateError.value = null
}

const today = () => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'))
const defaultWallet = () =>
  (props.wallets.find((w) => w.is_default) ?? props.wallets[0])?.id ?? null

function reset() {
  const tx = props.initial
  const d = tx ? null : props.draft
  kind.value = tx?.kind ?? d?.kind ?? 'expense'
  amount.setValue(tx ? tx.amount : (d?.amount ?? null))
  categoryId.value = tx?.category?.id ?? d?.category_id ?? null
  walletId.value = tx?.wallet.id ?? d?.wallet_id ?? defaultWallet()
  date.value = tx?.occurred_on ?? d?.occurred_on ?? today()
  note.value = tx?.note ?? d?.note ?? ''
  amountError.value = null
  dateError.value = null
  walletError.value = null
  scannedFrom.value = null
}

watch(
  () => props.open,
  (open) => {
    if (open) reset()
  },
  { immediate: true },
)
// Wallets may arrive after the modal opened (first load).
watch(
  () => props.wallets,
  () => {
    if (props.open && walletId.value == null) walletId.value = defaultWallet()
  },
)
watch(walletId, (id) => {
  if (id != null) walletError.value = null
})

const categoryOptions = computed(() =>
  props.categories
    .filter((c) => c.kind === kind.value)
    .map((c) => ({ value: c.id, label: `${c.icon} ${c.name}` })),
)
const walletOptions = computed(() => props.wallets.map((w) => ({ value: w.id, label: w.name })))

function setKind(k: TxKind) {
  if (k === kind.value) return
  kind.value = k
  // Categories are per kind: the old selection cannot belong to the new list.
  categoryId.value = null
}

function onSubmit() {
  const value = amount.value() ?? 0
  amountError.value =
    value <= 0
      ? t('transactions.form.amountPositive')
      : value > MAX_AMOUNT
        ? t('transactions.form.amountMax')
        : null
  dateError.value = /^\d{4}-\d{2}-\d{2}$/.test(date.value)
    ? null
    : t('transactions.form.dateRequired')
  walletError.value = walletId.value == null ? t('transactions.form.walletRequired') : null
  if (amountError.value || dateError.value || walletId.value == null) return
  emit('submit', {
    kind: kind.value,
    amount: value,
    category_id: categoryId.value,
    wallet_id: walletId.value,
    note: note.value.trim(),
    occurred_on: date.value,
  })
}
</script>

<template>
  <Modal
    :open="open"
    :title="initial ? t('transactions.edit') : t('transactions.add')"
    @close="emit('close')"
  >
    <form
      :id="formId"
      data-test="tx-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <ReceiptScanButton v-if="canScan" @scanned="applyScan" />
      <p
        v-if="scannedFrom"
        class="-mt-1 rounded-inner bg-accent/10 px-3 py-2 text-sm text-fg"
        data-test="scan-note"
        role="status"
      >
        {{ t('transactions.scan.filled', { merchant: scannedFrom }) }}
      </p>

      <KindToggle
        :model-value="kind"
        :label="t('transactions.form.kind')"
        @update:model-value="setKind"
      />

      <AppInput
        v-model="amount.model.value"
        :label="t('transactions.form.amount')"
        prefix="Rp"
        data-test="tx-amount"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        data-autofocus
        class="font-display text-lg font-semibold tabular-nums"
        :error="amountError"
        @input.capture="amount.onInput"
      />

      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <AppSelect
          v-model="categoryId"
          :label="t('common.category')"
          data-test="tx-category"
          :placeholder="t('common.noCategory')"
          :options="categoryOptions"
        />
        <AppSelect
          v-model="walletId"
          :label="t('common.wallet')"
          data-test="tx-wallet"
          :options="walletOptions"
          :error="walletError"
        />
      </div>

      <AppInput
        v-model="date"
        :label="t('transactions.form.date')"
        type="date"
        data-test="tx-date"
        required
        :error="dateError"
      />

      <AppInput
        v-model="note"
        :label="t('transactions.form.note')"
        data-test="tx-note"
        :placeholder="t('transactions.form.notePlaceholder')"
        :maxlength="NOTE_MAX"
        autocomplete="off"
      />

      <FormAlert v-if="error" :message="error" />
    </form>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton
        variant="primary"
        type="submit"
        :form="formId"
        :loading="submitting"
        :disabled="wallets.length === 0"
      >
        {{ t('common.save') }}
      </AppButton>
    </template>
  </Modal>
</template>
