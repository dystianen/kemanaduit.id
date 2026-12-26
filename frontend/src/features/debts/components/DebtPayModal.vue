<script setup lang="ts">
import { Trash2 } from 'lucide-vue-next'
import { computed, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { ApiError } from '@/shared/api/client'
import type { Debt, Wallet } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate } from '@/shared/lib/period'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import { useToast } from '@/shared/ui/useToast'
import { useDeleteDebtPayment, usePayDebt } from '../api'

const props = withDefaults(
  defineProps<{
    debt: Debt | null
    gid: number | undefined
    wallets?: Wallet[]
    /** Today in the user's timezone (yyyy-mm-dd). */
    today?: string
  }>(),
  { wallets: () => [], today: '' },
)
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const toast = useToast()
const formId = useId()

const pay = usePayDebt(() => props.gid)
const undoPay = useDeleteDebtPayment(() => props.gid)
const amountError = ref<string | null>(null)
const formError = ref<string | null>(null)
const amount = useRupiahInput({ onChange: () => (amountError.value = null) })
const walletId = ref<number | null>(null)
const paidOn = ref('')
const walletOptions = computed(() => props.wallets.map((w) => ({ value: w.id, label: w.name })))
const lent = computed(() => props.debt?.direction === 'lent')

watch(
  () => props.debt?.id,
  (id) => {
    if (id == null) return
    amount.setValue(props.debt?.remaining ?? null)
    // Start from the wallet the debt went through, else the main wallet.
    walletId.value = props.debt?.wallet?.id ?? props.wallets.find((w) => w.is_default)?.id ?? null
    paidOn.value = props.today
    amountError.value = null
    formError.value = null
  },
  { immediate: true },
)

async function onSubmit() {
  const d = props.debt
  const a = amount.value()
  if (!d) return
  if (a == null || a <= 0) {
    amountError.value = t('debts.pay.amountRequired')
    return
  }
  if (a > d.remaining) {
    amountError.value = t('debts.pay.tooMuch', { amount: formatRupiah(d.remaining) })
    return
  }
  formError.value = null
  try {
    const updated = await pay.mutateAsync({
      id: d.id,
      amount: a,
      wallet_id: walletId.value,
      ...(paidOn.value && paidOn.value !== props.today ? { paid_on: paidOn.value } : {}),
    })
    toast.success(updated.settled ? t('debts.pay.settled') : t('debts.pay.saved'))
    emit('close')
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
  }
}

async function undo(payment: number) {
  const d = props.debt
  if (!d) return
  try {
    await undoPay.mutateAsync({ id: d.id, payment })
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  }
}
</script>

<template>
  <Modal
    :open="debt != null"
    :title="debt ? t('debts.pay.title', { person: debt.person }) : ''"
    :description="
      debt
        ? t('debts.pay.desc', {
            remaining: formatRupiah(debt.remaining),
            total: formatRupiah(debt.amount),
          })
        : undefined
    "
    @close="emit('close')"
  >
    <form
      v-if="debt && !debt.settled"
      :id="formId"
      data-test="debt-pay-form"
      class="flex flex-col gap-3"
      novalidate
      @submit.prevent="onSubmit"
    >
      <AppInput
        v-model="amount.model.value"
        :label="t('debts.pay.amount')"
        prefix="Rp"
        data-test="debt-pay-amount"
        inputmode="numeric"
        autocomplete="off"
        data-autofocus
        class="font-display text-lg font-semibold tabular-nums"
        :hint="t('debts.pay.hint')"
        :error="amountError"
        @input.capture="amount.onInput"
      />
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppSelect
          v-model="walletId"
          :label="lent ? t('debts.pay.wallet.lent') : t('debts.pay.wallet.borrowed')"
          :placeholder="t('debts.form.walletNone')"
          :options="walletOptions"
          data-test="debt-pay-wallet"
        />
        <AppInput
          v-model="paidOn"
          :label="t('debts.pay.date')"
          type="date"
          :max="today || undefined"
          data-test="debt-pay-date"
        />
      </div>
      <p v-if="walletId != null" class="-mt-1 text-xs text-fg-subtle">
        {{ t('debts.pay.walletHint') }}
      </p>
      <FormAlert v-if="formError" :message="formError" />
    </form>

    <section v-if="debt?.payments.length" class="mt-6" aria-labelledby="debt-history">
      <h3 id="debt-history" class="mb-2 text-sm font-semibold text-fg-muted">
        {{ t('debts.pay.history') }}
      </h3>
      <ul class="flex flex-col gap-1.5">
        <li
          v-for="p in [...debt.payments].reverse()"
          :key="p.id"
          class="flex items-center gap-3 rounded-inner bg-glass px-3 py-2"
          data-test="debt-payment-row"
        >
          <div class="min-w-0 flex-1">
            <p class="text-sm font-semibold text-fg tabular-nums">{{ formatRupiah(p.amount) }}</p>
            <p class="text-xs text-fg-subtle">
              {{ formatShortDate(p.paid_on) }} ·
              {{ p.wallet ? p.wallet.name : t('debts.history.noWallet') }}
            </p>
          </div>
          <button
            type="button"
            class="grid size-10 shrink-0 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-expense/15 hover:text-expense disabled:opacity-40"
            :aria-label="t('debts.pay.undo')"
            :disabled="undoPay.isPending.value"
            @click="undo(p.id)"
          >
            <Trash2 :size="16" :stroke-width="1.75" aria-hidden="true" />
          </button>
        </li>
      </ul>
    </section>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.close') }}</AppButton>
      <AppButton
        v-if="debt && !debt.settled"
        variant="primary"
        type="submit"
        :form="formId"
        :loading="pay.isPending.value"
      >
        {{ t('debts.pay.submit') }}
      </AppButton>
    </template>
  </Modal>
</template>
