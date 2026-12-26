<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Goal, GoalInput, GoalWalletMode, Wallet } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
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
    initial?: Goal
    /** Wallets of the group, to keep the goal's money in. */
    wallets?: Wallet[]
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, wallets: () => [], error: null, submitting: false },
)
const emit = defineEmits<{ submit: [input: GoalInput]; close: [] }>()
const { t } = useI18n()
const formId = useId()

const MAX = 1_000_000_000_000
const name = ref('')
const icon = ref('')
const deadline = ref('')
const nameError = ref<string | null>(null)
const targetError = ref<string | null>(null)
const target = useRupiahInput({ onChange: () => (targetError.value = null) })

type Storage = 'none' | GoalWalletMode
const storage = ref<Storage>('none')
const walletId = ref<number | null>(null)
const walletError = ref<string | null>(null)
const storageOptions = computed(() => [
  { value: 'none' as const, label: t('goals.form.storage.none') },
  { value: 'earmark' as const, label: t('goals.form.storage.earmark') },
  { value: 'dedicated' as const, label: t('goals.form.storage.dedicated') },
])
/** A wallet that is the dedicated wallet of another goal can't be used again. */
const takenByOther = (w: Wallet) =>
  w.savings_goal != null &&
  !(props.initial?.wallet_mode === 'dedicated' && props.initial.wallet?.id === w.id)
const walletOptions = computed(() =>
  props.wallets
    .filter((w) => !takenByOther(w) && !(storage.value === 'dedicated' && w.is_default))
    .map((w) => ({ value: w.id, label: `${w.name} · ${formatRupiah(w.balance)}` })),
)
watch(storage, () => {
  walletError.value = null
  if (walletId.value != null && !walletOptions.value.some((o) => o.value === walletId.value))
    walletId.value = null
})
watch(walletId, () => (walletError.value = null))

function reset() {
  const g = props.initial
  name.value = g?.name ?? ''
  icon.value = g?.icon ?? ''
  deadline.value = g?.deadline ?? ''
  target.setValue(g?.target_amount ?? null)
  storage.value = g?.wallet_mode ?? 'none'
  walletId.value = g?.wallet?.id ?? null
  nameError.value = null
  targetError.value = null
  walletError.value = null
}
watch(
  () => props.open,
  (o) => o && reset(),
  { immediate: true },
)
watch(name, () => (nameError.value = null))

function onSubmit() {
  const n = name.value.trim()
  const amount = target.value()
  nameError.value = n && [...n].length <= 60 ? null : t('goals.form.nameRequired')
  targetError.value =
    amount != null && amount > 0 && amount <= MAX ? null : t('goals.form.targetInvalid')
  walletError.value =
    storage.value !== 'none' && walletId.value == null ? t('goals.form.walletRequired') : null
  if (nameError.value || targetError.value || walletError.value || amount == null) return
  const linked = storage.value !== 'none'
  const input: GoalInput = {
    name: n,
    target_amount: amount,
    deadline: deadline.value || null,
    wallet_id: linked ? walletId.value : null,
    wallet_mode: linked ? (storage.value as GoalWalletMode) : null,
  }
  if (icon.value.trim()) input.icon = icon.value.trim()
  emit('submit', input)
}
</script>

<template>
  <Modal :open="open" :title="initial ? t('goals.edit') : t('goals.add')" @close="emit('close')">
    <form
      :id="formId"
      data-test="goal-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <div class="grid grid-cols-[5rem_minmax(0,1fr)] gap-4">
        <AppInput
          v-model="icon"
          :label="t('goals.form.icon')"
          data-test="goal-icon"
          placeholder="🎯"
          maxlength="8"
          autocomplete="off"
          class="text-lg"
        />
        <AppInput
          v-model="name"
          :label="t('common.name')"
          data-test="goal-name"
          :placeholder="t('goals.form.namePlaceholder')"
          maxlength="60"
          autocomplete="off"
          data-autofocus
          :error="nameError"
        />
      </div>
      <AppInput
        v-model="target.model.value"
        :label="t('goals.form.target')"
        prefix="Rp"
        data-test="goal-target"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="font-display text-lg font-semibold tabular-nums"
        :error="targetError"
        @input.capture="target.onInput"
      />
      <AppInput
        v-model="deadline"
        :label="t('goals.form.deadline')"
        type="date"
        data-test="goal-deadline"
        :hint="t('goals.form.deadlineHint')"
      />
      <SegmentedToggle
        v-model="storage"
        :label="t('goals.form.storage.label')"
        :options="storageOptions"
        data-test="goal-storage"
      />
      <p class="-mt-2 text-xs text-fg-subtle">{{ t(`goals.form.storage.hint.${storage}`) }}</p>
      <AppSelect
        v-if="storage !== 'none'"
        v-model="walletId"
        :label="
          storage === 'dedicated' ? t('goals.form.walletDedicated') : t('goals.form.walletEarmark')
        "
        :placeholder="t('goals.form.walletPick')"
        :options="walletOptions"
        :error="walletError"
        data-test="goal-wallet"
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
