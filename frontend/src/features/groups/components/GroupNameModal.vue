<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ref, useId, watch } from 'vue'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'

/** Create a group (no `initial`) or rename one. */
const props = withDefaults(
  defineProps<{
    open: boolean
    initial?: string
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, error: null, submitting: false },
)
const emit = defineEmits<{ submit: [name: string]; close: [] }>()
const { t } = useI18n()

const MAX = 100
const formId = useId()
const name = ref('')
const nameError = ref<string | null>(null)

watch(
  () => props.open,
  (open) => {
    if (!open) return
    name.value = props.initial ?? ''
    nameError.value = null
  },
  { immediate: true },
)
watch(name, () => (nameError.value = null))

function onSubmit() {
  const n = name.value.trim()
  nameError.value = !n
    ? t('groups.form.nameRequired')
    : [...n].length > MAX
      ? t('groups.form.nameMax', { max: MAX })
      : null
  if (!nameError.value) emit('submit', n)
}
</script>

<template>
  <Modal
    :open="open"
    :title="initial === undefined ? t('groups.create') : t('groups.rename')"
    size="sm"
    @close="emit('close')"
  >
    <form
      :id="formId"
      data-test="group-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <AppInput
        v-model="name"
        :label="t('groups.form.name')"
        data-test="group-name"
        :placeholder="t('groups.form.namePlaceholder')"
        :maxlength="MAX"
        autocomplete="off"
        data-autofocus
        :error="nameError"
      />
      <FormAlert v-if="error" :message="error" />
    </form>
    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton variant="primary" type="submit" :form="formId" :loading="submitting">
        {{ initial === undefined ? t('groups.create') : t('common.save') }}
      </AppButton>
    </template>
  </Modal>
</template>
