<script setup lang="ts">
import { ArrowUpDown } from 'lucide-vue-next'
import { computed, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import type { Transfer, TransferInput, Wallet } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { todayInTimezone, toIsoDate } from '@/shared/lib/period'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    wallets: Wallet[]
    initial?: Transfer
    /** Source wallet preselected for a new transfer. */
    fromId?: number | null
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, fromId: null, error: null, submitting: false },
)
const emit = defineEmits<{ submit: [input: TransferInput]; close: [] }>()
const { t } = useI18n()
const session = useSessionStore()
const formId = useId()

const MAX = 1_000_000_000_000
const from = ref<number | null>(null)
const to = ref<number | null>(null)
const note = ref('')
const date = ref('')
const walletError = ref<string | null>(null)
const amountError = ref<string | null>(null)
const feeError = ref<string | null>(null)
const amount = useRupiahInput({ onChange: () => (amountError.value = null) })
const fee = useRupiahInput({ onChange: () => (feeError.value = null) })

const options = computed(() =>
  props.wallets.map((w) => ({ value: w.id, label: `${w.name} · ${formatRupiah(w.balance)}` })),
)
const today = () => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'))

function reset() {
  const tr = props.initial
  const first = props.fromId ?? props.wallets.find((w) => w.is_default)?.id ?? null
  from.value = tr?.from_wallet.id ?? first
  to.value = tr?.to_wallet.id ?? props.wallets.find((w) => w.id !== from.value)?.id ?? null
  note.value = tr?.note ?? ''
  date.value = tr?.occurred_on ?? today()
  amount.setValue(tr?.amount ?? null)
  fee.setValue(tr && tr.fee > 0 ? tr.fee : null)
  walletError.value = null
  amountError.value = null
  feeError.value = null
}
watch(
  () => props.open,
  (o) => o && reset(),
  { immediate: true },
)
watch([from, to], () => (walletError.value = null))

function swap() {
  ;[from.value, to.value] = [to.value, from.value]
}

function onSubmit() {
  const a = amount.value()
  const f = fee.value() ?? 0
  walletError.value =
    from.value == null || to.value == null
      ? t('transfers.form.walletRequired')
      : from.value === to.value
        ? t('transfers.form.sameWallet')
        : null
  amountError.value = a != null && a > 0 && a <= MAX ? null : t('transfers.form.amountInvalid')
  feeError.value = f >= 0 && f <= MAX ? null : t('transfers.form.amountInvalid')
  if (walletError.value || amountError.value || feeError.value) return
  if (a == null || from.value == null || to.value == null) return
  emit('submit', {
    from_wallet_id: from.value,
    to_wallet_id: to.value,
    amount: a,
    fee: f,
    note: note.value.trim(),
    occurred_on: date.value || today(),
  })
}
</script>

<template>
  <Modal
    :open="open"
    :title="initial ? t('transfers.edit') : t('transfers.add')"
    @close="emit('close')"
  >
    <form
      :id="formId"
      data-test="transfer-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <div class="flex flex-col gap-2">
        <AppSelect
          v-model="from"
          :label="t('transfers.form.from')"
          data-test="transfer-from"
          :options="options"
        />
        <div class="flex justify-center">
          <button
            type="button"
            class="grid size-10 place-items-center rounded-full border border-glass-border bg-glass-strong text-fg-muted transition-colors hover:text-fg"
            :aria-label="t('transfers.form.swap')"
            data-test="transfer-swap"
            @click="swap"
          >
            <ArrowUpDown :size="18" :stroke-width="1.75" aria-hidden="true" />
          </button>
        </div>
        <AppSelect
          v-model="to"
          :label="t('transfers.form.to')"
          data-test="transfer-to"
          :options="options"
          :error="walletError"
        />
      </div>
      <AppInput
        v-model="amount.model.value"
        :label="t('common.amount')"
        prefix="Rp"
        data-test="transfer-amount"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="font-display text-lg font-semibold tabular-nums"
        data-autofocus
        :error="amountError"
        @input.capture="amount.onInput"
      />
      <div class="grid gap-4 sm:grid-cols-2">
        <AppInput
          v-model="fee.model.value"
          :label="t('transfers.form.fee')"
          :hint="t('transfers.form.feeHint')"
          prefix="Rp"
          data-test="transfer-fee"
          inputmode="numeric"
          autocomplete="off"
          placeholder="0"
          :error="feeError"
          @input.capture="fee.onInput"
        />
        <AppInput
          v-model="date"
          :label="t('transfers.form.date')"
          type="date"
          data-test="transfer-date"
        />
      </div>
      <AppInput
        v-model="note"
        :label="t('transfers.form.note')"
        data-test="transfer-note"
        :placeholder="t('transfers.form.notePlaceholder')"
        maxlength="200"
        autocomplete="off"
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
