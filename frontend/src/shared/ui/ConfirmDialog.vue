<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import AppButton from './AppButton.vue'
import Modal from './Modal.vue'

withDefaults(
  defineProps<{
    open: boolean
    title: string
    message?: string
    confirmLabel?: string
    cancelLabel?: string
    danger?: boolean
    loading?: boolean
  }>(),
  {
    message: undefined,
    confirmLabel: undefined,
    cancelLabel: undefined,
    danger: true,
    loading: false,
  },
)
const emit = defineEmits<{ confirm: []; cancel: [] }>()
const { t } = useI18n()
</script>

<template>
  <Modal :open="open" :title="title" size="sm" @close="emit('cancel')">
    <p v-if="message" class="text-[15px] leading-relaxed text-fg-muted">{{ message }}</p>
    <slot />
    <template #footer>
      <AppButton variant="ghost" data-autofocus @click="emit('cancel')">{{
        cancelLabel ?? t('common.cancel')
      }}</AppButton>
      <AppButton
        :variant="danger ? 'danger' : 'primary'"
        :loading="loading"
        @click="emit('confirm')"
      >
        {{ confirmLabel ?? t('common.delete') }}
      </AppButton>
    </template>
  </Modal>
</template>
