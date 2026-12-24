<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { safeRedirect } from '@/app/router'
import PublicLayout from '@/layouts/PublicLayout.vue'
import { ApiError } from '@/shared/api/client'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppLogo from '@/shared/ui/AppLogo.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useAppConfig } from '../api'
import TelegramLoginButton from '../components/TelegramLoginButton.vue'
import { useSessionStore } from '../store'

const route = useRoute()
const router = useRouter()
const session = useSessionStore()
const config = useAppConfig()

const error = ref<string | null>(null)
const devId = ref('')
const devName = ref('')
const devBusy = ref(false)
const devIdError = computed(() =>
  devId.value !== '' && !/^\d{1,15}$/.test(String(devId.value).trim()) ? 'Isi dengan angka.' : null,
)

function done() {
  void router.replace(safeRedirect(route.query.redirect))
}

async function devLogin() {
  const id = String(devId.value).trim()
  const name = devName.value.trim()
  if (!/^\d{1,15}$/.test(id) || !name) {
    error.value = 'Isi Telegram ID (angka) dan nama.'
    return
  }
  error.value = null
  devBusy.value = true
  try {
    await session.devLogin(Number(id), name)
    done()
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Login gagal.'
  } finally {
    devBusy.value = false
  }
}
</script>

<template>
  <PublicLayout>
    <GlassCard padding="lg" class="flex flex-col items-center text-center">
      <AppLogo :size="56" />
      <h1 class="mt-6 text-[28px] leading-tight text-fg">Masuk ke CashTracker</h1>
      <p class="mt-2 max-w-xs text-[15px] leading-relaxed text-fg-muted">
        Catat pengeluaran lewat chat Telegram, pantau semuanya di sini.
      </p>

      <div class="mt-8 w-full">
        <Skeleton v-if="config.isPending.value" class="mx-auto h-12 w-60" rounded="control" />
        <p v-else-if="config.isError.value" class="text-sm text-expense" role="alert">
          Tidak dapat memuat konfigurasi server.
        </p>
        <TelegramLoginButton
          v-else
          :bot-username="config.data.value?.bot_username ?? ''"
          @success="done"
          @error="error = $event"
        />
      </div>

      <p class="mt-6 text-sm leading-relaxed text-fg-subtle">
        Atau ketik <span class="font-semibold text-fg-muted">/dashboard</span> di bot Telegram untuk
        link login
      </p>

      <p
        v-if="error"
        class="mt-4 w-full rounded-control bg-expense/10 px-4 py-3 text-sm text-expense"
        role="alert"
      >
        {{ error }}
      </p>

      <form
        v-if="config.data.value?.dev_login"
        class="mt-8 flex w-full flex-col gap-4 border-t border-glass-border pt-6 text-left"
        @submit.prevent="devLogin"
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
        <AppButton type="submit" variant="ghost" block :loading="devBusy">Masuk (dev)</AppButton>
      </form>
    </GlassCard>
  </PublicLayout>
</template>
