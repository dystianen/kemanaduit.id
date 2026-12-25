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
import { ApiError } from '@/shared/api/client'
import DevLoginForm from '../components/DevLoginForm.vue'
import GoogleSignInButton from '../components/GoogleSignInButton.vue'
import { useSessionStore } from '../store'
import TelegramLoginButton from '../components/TelegramLoginButton.vue'

const route = useRoute()
const router = useRouter()
const config = useAppConfig()
const { t, locale } = useI18n()

const session = useSessionStore()
const error = ref<string | null>(null)
const googleBusy = ref(false)

async function google(credential: string) {
  error.value = null
  googleBusy.value = true
  try {
    await session.loginGoogle(credential)
    done()
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : t('auth.google.failed')
  } finally {
    googleBusy.value = false
  }
}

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

      <div class="mt-8 flex w-full flex-col items-center gap-4">
        <Skeleton v-if="config.isPending.value" class="mx-auto h-12 w-60" rounded="control" />
        <p v-else-if="config.isError.value" class="text-sm text-expense" role="alert">
          {{ t('common.configFailed') }}
        </p>
        <template v-else>
          <template v-if="config.data.value?.google_client_id">
            <GoogleSignInButton
              :client-id="config.data.value.google_client_id"
              @credential="google"
              @error="error = t('auth.google.unavailable')"
            />
            <p v-if="googleBusy" class="text-sm text-fg-muted" role="status">
              {{ t('auth.google.verifying') }}
            </p>
            <div
              class="flex w-full items-center gap-3 text-xs tracking-wider text-fg-subtle uppercase"
              aria-hidden="true"
            >
              <span class="h-px flex-1 bg-glass-border" />
              {{ t('auth.or') }}
              <span class="h-px flex-1 bg-glass-border" />
            </div>
          </template>
          <TelegramLoginButton
            :bot-username="config.data.value?.bot_username ?? ''"
            @success="done"
            @error="error = $event"
          />
        </template>
      </div>

      <I18nT keypath="auth.orType" tag="p" class="mt-6 text-sm leading-relaxed text-fg-subtle">
        <template #command>
          <span class="font-semibold text-fg-muted">/dashboard</span>
        </template>
      </I18nT>
      <p
        v-if="config.data.value?.google_client_id"
        class="mt-2 text-xs leading-relaxed text-fg-subtle"
      >
        {{ t('auth.newHere') }}
      </p>

      <p
        v-if="error"
        class="mt-4 w-full rounded-control bg-expense/10 px-4 py-3 text-sm text-expense"
        role="alert"
      >
        {{ error }}
      </p>

      <details
        v-if="config.data.value?.dev_login"
        class="mt-8 w-full border-t border-glass-border pt-4 text-left"
      >
        <summary
          class="cursor-pointer text-xs font-semibold tracking-wider text-fg-subtle uppercase"
        >
          {{ t('auth.dev.mode') }}
        </summary>
        <DevLoginForm class="mt-4" @success="done" @error="error = $event" />
      </details>
    </GlassCard>
  </PublicLayout>
</template>
