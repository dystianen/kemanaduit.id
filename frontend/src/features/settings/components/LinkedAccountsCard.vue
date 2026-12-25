<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { AtSign, Mail, Send } from 'lucide-vue-next'
import { onBeforeUnmount, ref } from 'vue'
import { authApi, useAppConfig } from '@/features/auth/api'
import GoogleSignInButton from '@/features/auth/components/GoogleSignInButton.vue'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import AppButton from '@/shared/ui/AppButton.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useToast } from '@/shared/ui/useToast'

const session = useSessionStore()
const config = useAppConfig()
const toast = useToast()
const { t } = useI18n()

const error = ref<string | null>(null)
const linkingGoogle = ref(false)
const openingTelegram = ref(false)
/** The connect link was opened; waiting for the user to press Start in Telegram. */
const waitingTelegram = ref(false)

async function linkGoogle(credential: string) {
  error.value = null
  linkingGoogle.value = true
  const before = session.me?.id
  try {
    await session.linkGoogle(credential)
    toast.success(
      session.me?.id === before ? t('settings.google.linked') : t('settings.google.switched'),
    )
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : t('auth.google.failed')
  } finally {
    linkingGoogle.value = false
  }
}

async function connectTelegram() {
  error.value = null
  openingTelegram.value = true
  // Open the tab right away (inside the click) so it is not blocked as a popup.
  const tab = window.open('', '_blank')
  try {
    const { url } = await authApi.telegramLink()
    if (tab) tab.location.href = url
    else window.location.href = url
    waitingTelegram.value = true
  } catch (e) {
    tab?.close()
    error.value = e instanceof ApiError ? e.message : t('settings.telegram.failed')
  } finally {
    openingTelegram.value = false
  }
}

/** Back from Telegram: pick up the connection. */
async function onFocus() {
  if (!waitingTelegram.value) return
  try {
    const me = await session.refresh()
    if (me?.telegram_linked) {
      waitingTelegram.value = false
      toast.success(t('settings.telegram.linked'))
    }
  } catch {
    // Signed out (account merged from the bot) or offline: the app handles it.
  }
}
window.addEventListener('focus', onFocus)
onBeforeUnmount(() => window.removeEventListener('focus', onFocus))
</script>

<template>
  <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="linked-heading">
    <h2 id="linked-heading" class="text-xl text-fg">{{ t('settings.linked') }}</h2>
    <p class="mt-1 text-sm text-fg-muted">{{ t('settings.linkedDesc') }}</p>

    <ul class="mt-4 flex flex-col gap-3">
      <li
        class="flex flex-wrap items-center gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
      >
        <span
          class="grid size-10 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
          aria-hidden="true"
        >
          <Mail :size="18" :stroke-width="1.75" />
        </span>
        <div class="min-w-0 flex-1">
          <p class="text-xs text-fg-subtle">Google</p>
          <p class="truncate text-[15px] font-semibold text-fg" data-test="settings-google">
            {{ session.me?.google_email ?? t('settings.notLinked') }}
          </p>
        </div>
        <div
          v-if="!session.me?.google_email && config.data.value?.google_client_id"
          class="w-full sm:w-60"
          :aria-busy="linkingGoogle || undefined"
        >
          <GoogleSignInButton
            :client-id="config.data.value.google_client_id"
            text="continue_with"
            @credential="linkGoogle"
            @error="error = t('auth.google.unavailable')"
          />
        </div>
      </li>

      <li
        class="flex flex-wrap items-center gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
      >
        <span
          class="grid size-10 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
          aria-hidden="true"
        >
          <AtSign :size="18" :stroke-width="1.75" />
        </span>
        <div class="min-w-0 flex-1">
          <p class="text-xs text-fg-subtle">Telegram</p>
          <p class="truncate text-[15px] font-semibold text-fg" data-test="settings-telegram">
            {{
              session.me?.telegram_username
                ? `@${session.me.telegram_username}`
                : session.me?.telegram_linked
                  ? t('settings.linkedYes')
                  : t('settings.notLinked')
            }}
          </p>
        </div>
        <AppButton
          v-if="!session.me?.telegram_linked && config.data.value?.bot_username"
          variant="primary"
          size="sm"
          :loading="openingTelegram"
          data-test="connect-telegram"
          @click="connectTelegram"
        >
          <Send :size="16" :stroke-width="1.75" aria-hidden="true" />
          {{ t('settings.telegram.connect') }}
        </AppButton>
        <p
          v-if="waitingTelegram && !session.me?.telegram_linked"
          class="w-full text-sm text-fg-muted"
          role="status"
        >
          {{ t('settings.telegram.waiting') }}
        </p>
      </li>
    </ul>

    <FormAlert v-if="error" class="mt-4" :message="error" />
  </GlassCard>
</template>
