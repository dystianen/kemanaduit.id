<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { computed, ref } from 'vue'
import { ApiError } from '@/shared/api/client'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import { useSessionStore } from '../store'

/** Developer login (only rendered when the server reports `dev_login: true`). */
const emit = defineEmits<{ success: []; error: [message: string | null] }>()

const session = useSessionStore()
const { t } = useI18n()
const devId = ref('')
const devName = ref('')
const busy = ref(false)
const devIdError = computed(() =>
  devId.value !== '' && !/^\d{1,15}$/.test(String(devId.value).trim())
    ? t('auth.dev.idDigits')
    : null,
)

async function submit() {
  const id = String(devId.value).trim()
  const name = devName.value.trim()
  if (!/^\d{1,15}$/.test(id) || !name) {
    emit('error', t('auth.dev.required'))
    return
  }
  emit('error', null)
  busy.value = true
  try {
    await session.devLogin(Number(id), name)
    emit('success')
  } catch (e) {
    emit('error', e instanceof ApiError ? e.message : t('auth.loginFailed'))
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <form
    class="flex w-full flex-col gap-4 border-t border-glass-border pt-6 text-left"
    data-test="dev-login"
    @submit.prevent="submit"
  >
    <p class="text-xs font-semibold tracking-wider text-accent uppercase">
      {{ t('auth.dev.mode') }}
    </p>
    <AppInput
      v-model="devId"
      :label="t('auth.dev.idLabel')"
      inputmode="numeric"
      autocomplete="off"
      :placeholder="t('auth.dev.idPlaceholder')"
      :error="devIdError"
    />
    <AppInput
      v-model="devName"
      :label="t('common.name')"
      autocomplete="name"
      :placeholder="t('auth.dev.namePlaceholder')"
    />
    <AppButton type="submit" variant="ghost" block :loading="busy">{{
      t('auth.dev.submit')
    }}</AppButton>
  </form>
</template>
