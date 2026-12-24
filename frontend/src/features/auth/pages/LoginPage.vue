<script setup lang="ts">
import { ref } from 'vue'
import { I18nT, useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { safeRedirect } from '@/app/router'
import PublicLayout from '@/layouts/PublicLayout.vue'
import { queryClient } from '@/shared/api/queryClient'
import { setLocale, type Locale } from '@/shared/i18n'
import AppLogo from '@/shared/ui/AppLogo.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useAppConfig } from '../api'
import DevLoginForm from '../components/DevLoginForm.vue'
import TelegramLoginButton from '../components/TelegramLoginButton.vue'

const route = useRoute()
const router = useRouter()
const config = useAppConfig()
const { t, locale } = useI18n()

const error = ref<string | null>(null)

const languages: { value: Locale; label: string }[] = [
  { value: 'id', label: 'ID' },
  { value: 'en', label: 'EN' },
]

/** Pre-login choice: remembered, and sent as the new account's language on first login. */
function pickLanguage(l: Locale) {
  if (setLocale(l, { persist: true })) {
    error.value = null
    void queryClient.invalidateQueries()
  }
}

function done() {
  void router.replace(safeRedirect(route.query.redirect))
}
</script>

<template>
  <PublicLayout>
    <div
      class="glass mb-3 ml-auto flex w-fit rounded-full p-1"
      role="group"
      :aria-label="t('auth.language')"
      data-test="login-language"
    >
      <button
        v-for="l in languages"
        :key="l.value"
        type="button"
        :lang="l.value"
        :data-test="`login-lang-${l.value}`"
        :aria-pressed="locale === l.value"
        :class="[
          'h-11 min-w-11 rounded-full px-3 text-xs font-semibold tracking-wider transition-colors',
          locale === l.value ? 'bg-fg text-on-accent' : 'text-fg-muted hover:text-fg',
        ]"
        @click="pickLanguage(l.value)"
      >
        {{ l.label }}
      </button>
    </div>

    <GlassCard padding="lg" class="flex flex-col items-center text-center">
      <AppLogo :size="56" />
      <p class="mt-3 text-sm font-semibold tracking-wide text-fg-subtle">kemanaduit.id</p>
      <h1 class="mt-4 text-[28px] leading-tight text-fg">{{ t('auth.title') }}</h1>
      <p class="mt-2 max-w-xs text-[15px] leading-relaxed text-fg-muted">
        {{ t('auth.tagline') }}
      </p>

      <div class="mt-8 w-full">
        <Skeleton v-if="config.isPending.value" class="mx-auto h-12 w-60" rounded="control" />
        <p v-else-if="config.isError.value" class="text-sm text-expense" role="alert">
          {{ t('common.configFailed') }}
        </p>
        <TelegramLoginButton
          v-else
          :bot-username="config.data.value?.bot_username ?? ''"
          @success="done"
          @error="error = $event"
        />
      </div>

      <I18nT keypath="auth.orType" tag="p" class="mt-6 text-sm leading-relaxed text-fg-subtle">
        <template #command>
          <span class="font-semibold text-fg-muted">/dashboard</span>
        </template>
      </I18nT>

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
