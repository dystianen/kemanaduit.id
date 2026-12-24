<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { ApiError } from '@/shared/api/client'
import type { TelegramAuthPayload } from '@/shared/api/types'
import { useSessionStore } from '../store'

declare global {
  interface Window {
    onTelegramAuth?: (user: TelegramAuthPayload) => void
  }
}

const props = defineProps<{ botUsername: string }>()
const emit = defineEmits<{ success: []; error: [message: string] }>()

const session = useSessionStore()
const { t } = useI18n()
const container = ref<HTMLElement | null>(null)
const busy = ref(false)

onMounted(() => {
  if (!props.botUsername || !container.value) return
  window.onTelegramAuth = async (user) => {
    busy.value = true
    try {
      await session.loginTelegram(user)
      emit('success')
    } catch (e) {
      emit('error', e instanceof ApiError ? e.message : t('auth.telegram.failed'))
    } finally {
      busy.value = false
    }
  }
  const script = document.createElement('script')
  script.src = 'https://telegram.org/js/telegram-widget.js?22'
  script.async = true
  script.dataset.telegramLogin = props.botUsername
  script.dataset.size = 'large'
  script.dataset.radius = '14'
  script.dataset.onauth = 'onTelegramAuth(user)'
  script.dataset.requestAccess = 'write'
  container.value.appendChild(script)
})

onBeforeUnmount(() => {
  delete window.onTelegramAuth
  container.value?.replaceChildren()
})
</script>

<template>
  <div
    v-if="botUsername"
    class="flex min-h-12 flex-col items-center justify-center gap-2"
    :aria-busy="busy || undefined"
  >
    <div ref="container" class="flex min-h-12 items-center justify-center" />
    <p v-if="busy" class="text-sm text-fg-muted" role="status">
      {{ t('auth.telegram.verifying') }}
    </p>
  </div>
  <p
    v-else
    class="rounded-control border border-glass-border bg-glass px-4 py-3 text-center text-sm text-fg-muted"
  >
    {{ t('auth.telegram.notConfigured') }}
  </p>
</template>
