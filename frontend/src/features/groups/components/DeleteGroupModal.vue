<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { computed, ref, useId, watch } from 'vue'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'

/** Type-the-name confirmation before permanently deleting a shared group. */
const props = withDefaults(
  defineProps<{ open: boolean; name: string; error?: string | null; submitting?: boolean }>(),
  { error: null, submitting: false },
)
const emit = defineEmits<{ confirm: []; close: [] }>()
const { t } = useI18n()

const formId = useId()
const typed = ref('')
const matches = computed(() => typed.value.trim() === props.name)

watch(
  () => props.open,
  (open) => {
    if (open) typed.value = ''
  },
  { immediate: true },
)

function onSubmit() {
  if (matches.value && !props.submitting) emit('confirm')
}
</script>

<template>
  <Modal :open="open" :title="t('groups.deleteTitle', { name })" size="sm" @close="emit('close')">
    <form
      :id="formId"
      data-test="delete-group-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <p class="text-[15px] leading-relaxed text-fg-muted">{{ t('groups.deleteBody') }}</p>
      <p class="text-sm leading-relaxed text-fg-subtle">{{ t('groups.deleteTip') }}</p>
      <AppInput
        v-model="typed"
        :label="t('groups.deleteConfirmLabel')"
        data-test="delete-group-confirm"
        autocomplete="off"
        data-autofocus
      />
      <FormAlert v-if="error" :message="error" />
    </form>
    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton
        variant="danger"
        type="submit"
        :form="formId"
        :disabled="!matches"
        :loading="submitting"
      >
        {{ t('groups.deleteConfirm') }}
      </AppButton>
    </template>
  </Modal>
</template>
