<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { safeRedirect } from '@/app/router'
import PublicLayout from '@/layouts/PublicLayout.vue'
import AppLogo from '@/shared/ui/AppLogo.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useAppConfig } from '../api'
import DevLoginForm from '../components/DevLoginForm.vue'
import TelegramLoginButton from '../components/TelegramLoginButton.vue'

const route = useRoute()
const router = useRouter()
const config = useAppConfig()

const error = ref<string | null>(null)

function done() {
  void router.replace(safeRedirect(route.query.redirect))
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

      <DevLoginForm
        v-if="config.data.value?.dev_login"
        class="mt-8"
        @success="done"
        @error="error = $event"
      />
    </GlassCard>
  </PublicLayout>
</template>
