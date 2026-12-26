<script setup lang="ts">
import { CircleCheck, Send } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { useTelegramConnect } from '@/features/auth/lib/useTelegramConnect'
import AppButton from '@/shared/ui/AppButton.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'

defineProps<{ linked: boolean }>()
const { t } = useI18n()
const { opening, waiting, error, connect } = useTelegramConnect()
const points = [
  { key: 'point1', icon: '💬' },
  { key: 'point2', icon: '🧾' },
  { key: 'point3', icon: '⏰' },
]
</script>

<template>
  <div class="flex flex-col gap-4" data-test="setup-telegram">
    <ul class="flex flex-col gap-2 text-sm text-fg-muted">
      <li v-for="p in points" :key="p.key" class="flex items-baseline gap-2.5">
        <span class="w-5 shrink-0 text-center" aria-hidden="true">{{ p.icon }}</span>
        <span>{{ t(`setup.telegram.${p.key}`) }}</span>
      </li>
    </ul>
    <div
      v-if="linked"
      class="flex items-center gap-2 rounded-inner bg-income/12 px-4 py-3 text-sm font-semibold text-income"
      data-test="setup-telegram-done"
    >
      <CircleCheck :size="18" :stroke-width="1.75" aria-hidden="true" />
      {{ t('setup.telegram.done') }}
    </div>
    <template v-else>
      <AppButton
        variant="accent"
        class="self-start"
        :loading="opening"
        data-test="setup-telegram-connect"
        @click="connect"
      >
        <Send :size="18" :stroke-width="1.75" aria-hidden="true" />
        {{ t('settings.telegram.connect') }}
      </AppButton>
      <p v-if="waiting" class="text-sm text-fg-muted" role="status">
        {{ t('settings.telegram.waiting') }}
      </p>
      <FormAlert v-if="error" :message="error" />
    </template>
  </div>
</template>
