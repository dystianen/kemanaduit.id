<script setup lang="ts">
import { ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Goal, GoalInput } from '@/shared/api/types'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'

const props = withDefaults(
  defineProps<{ open: boolean; initial?: Goal; error?: string | null; submitting?: boolean }>(),
  { initial: undefined, error: null, submitting: false },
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

function reset() {
  const g = props.initial
  name.value = g?.name ?? ''
  icon.value = g?.icon ?? ''
  deadline.value = g?.deadline ?? ''
  target.setValue(g?.target_amount ?? null)
  nameError.value = null
  targetError.value = null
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
  if (nameError.value || targetError.value || amount == null) return
  const input: GoalInput = { name: n, target_amount: amount, deadline: deadline.value || null }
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
        @input="target.onInput"
      />
      <AppInput
        v-model="deadline"
        :label="t('goals.form.deadline')"
        type="date"
        data-test="goal-deadline"
        :hint="t('goals.form.deadlineHint')"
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
