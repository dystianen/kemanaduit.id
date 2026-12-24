<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Debt, DebtDirection, DebtInput } from '@/shared/api/types'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import SegmentedToggle from '@/shared/ui/SegmentedToggle.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    initial?: Debt
    /** Direction preselected for a new entry. */
    direction?: DebtDirection
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, direction: 'lent', error: null, submitting: false },
)
const emit = defineEmits<{ submit: [input: DebtInput]; close: [] }>()
const { t } = useI18n()
const formId = useId()

const MAX = 1_000_000_000_000
const dir = ref<DebtDirection>('lent')
const person = ref('')
const note = ref('')
const dueOn = ref('')
const personError = ref<string | null>(null)
const amountError = ref<string | null>(null)
const amount = useRupiahInput({ onChange: () => (amountError.value = null) })
const options = computed(() => [
  { value: 'lent' as const, label: t('debts.lent') },
  { value: 'borrowed' as const, label: t('debts.borrowed') },
])

function reset() {
  const d = props.initial
  dir.value = d?.direction ?? props.direction
  person.value = d?.person ?? ''
  note.value = d?.note ?? ''
  dueOn.value = d?.due_on ?? ''
  amount.setValue(d?.amount ?? null)
  personError.value = null
  amountError.value = null
}
watch(
  () => props.open,
  (o) => o && reset(),
  { immediate: true },
)
watch(person, () => (personError.value = null))

function onSubmit() {
  const p = person.value.trim()
  const a = amount.value()
  personError.value = p && [...p].length <= 60 ? null : t('debts.form.personRequired')
  amountError.value = a != null && a > 0 && a <= MAX ? null : t('debts.form.amountInvalid')
  if (personError.value || amountError.value || a == null) return
  emit('submit', {
    direction: dir.value,
    person: p,
    amount: a,
    note: note.value.trim(),
    due_on: dueOn.value || null,
  })
}
</script>

<template>
  <Modal :open="open" :title="initial ? t('debts.edit') : t('debts.add')" @close="emit('close')">
    <form
      :id="formId"
      data-test="debt-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <SegmentedToggle v-model="dir" :label="t('debts.form.direction')" :options="options" />
      <AppInput
        v-model="person"
        :label="dir === 'lent' ? t('debts.form.who.lent') : t('debts.form.who.borrowed')"
        data-test="debt-person"
        :placeholder="t('debts.form.personPlaceholder')"
        maxlength="60"
        autocomplete="off"
        data-autofocus
        :error="personError"
      />
      <AppInput
        v-model="amount.model.value"
        :label="t('common.amount')"
        prefix="Rp"
        data-test="debt-amount"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="font-display text-lg font-semibold tabular-nums"
        :error="amountError"
        @input="amount.onInput"
      />
      <AppInput
        v-model="note"
        :label="t('debts.form.note')"
        data-test="debt-note"
        :placeholder="t('debts.form.notePlaceholder')"
        maxlength="200"
        autocomplete="off"
      />
      <AppInput v-model="dueOn" :label="t('debts.form.due')" type="date" data-test="debt-due" />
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
