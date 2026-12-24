<script setup lang="ts">
import { computed, ref } from 'vue'
import { ApiError } from '@/shared/api/client'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import { useSessionStore } from '../store'

/** Developer login (only rendered when the server reports `dev_login: true`). */
const emit = defineEmits<{ success: []; error: [message: string | null] }>()

const session = useSessionStore()
const devId = ref('')
const devName = ref('')
const busy = ref(false)
const devIdError = computed(() =>
  devId.value !== '' && !/^\d{1,15}$/.test(String(devId.value).trim()) ? 'Isi dengan angka.' : null,
)

async function submit() {
  const id = String(devId.value).trim()
  const name = devName.value.trim()
  if (!/^\d{1,15}$/.test(id) || !name) {
    emit('error', 'Isi Telegram ID (angka) dan nama.')
    return
  }
  emit('error', null)
  busy.value = true
  try {
    await session.devLogin(Number(id), name)
    emit('success')
  } catch (e) {
    emit('error', e instanceof ApiError ? e.message : 'Login gagal.')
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
    <p class="text-xs font-semibold tracking-wider text-accent uppercase">Mode developer</p>
    <AppInput
      v-model="devId"
      label="Telegram ID"
      inputmode="numeric"
      autocomplete="off"
      placeholder="mis. 1001"
      :error="devIdError"
    />
    <AppInput v-model="devName" label="Nama" autocomplete="name" placeholder="mis. Budi" />
    <AppButton type="submit" variant="ghost" block :loading="busy">Masuk (dev)</AppButton>
  </form>
</template>
