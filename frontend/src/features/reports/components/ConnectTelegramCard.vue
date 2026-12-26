<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Send, X } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useAppConfig } from '@/features/auth/api'
import { useTelegramConnect } from '@/features/auth/lib/useTelegramConnect'
import { useSessionStore } from '@/features/auth/store'
import AppButton from '@/shared/ui/AppButton.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'

/**
 * Overview nudge for accounts without Telegram (e.g. just signed up with Google): connecting here
 * links the bot to this account, instead of the bot creating a second, separate account.
 * "Later" hides it for a week.
 */
const SNOOZE_KEY = 'kd:telegram-nudge-snoozed'
const SNOOZE_MS = 7 * 24 * 60 * 60 * 1000

function readSnoozed(): boolean {
  try {
    const at = Number(localStorage.getItem(SNOOZE_KEY))
    return Number.isFinite(at) && at > 0 && Date.now() - at < SNOOZE_MS
  } catch {
    return false
  }
}

const session = useSessionStore()
const config = useAppConfig()
const { t } = useI18n()
const { opening, waiting, error, connect } = useTelegramConnect()

const snoozed = ref(readSnoozed())
const visible = computed(
  () =>
    !!session.me &&
    !session.me.telegram_linked &&
    !!config.data.value?.bot_username &&
    !snoozed.value,
)

function snooze() {
  snoozed.value = true
  try {
    localStorage.setItem(SNOOZE_KEY, String(Date.now()))
  } catch {
    // Storage disabled: hidden for this visit only.
  }
}
</script>

<template>
  <section
    v-if="visible"
    class="glass reveal relative flex flex-col gap-3 rounded-inner p-4 pr-14 md:col-span-6 md:flex-row md:items-center md:p-5 md:pr-16 lg:col-span-12"
    aria-labelledby="tg-nudge-title"
    data-test="telegram-nudge"
  >
    <span
      class="grid size-11 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
      aria-hidden="true"
    >
      <Send :size="20" :stroke-width="1.75" />
    </span>
    <div class="min-w-0 flex-1">
      <h2 id="tg-nudge-title" class="text-[15px] font-semibold text-fg">
        {{ t('overview.telegramNudge.title') }}
      </h2>
      <p class="mt-0.5 text-sm text-fg-muted" role="status">
        {{ waiting ? t('settings.telegram.waiting') : t('overview.telegramNudge.text') }}
      </p>
      <FormAlert v-if="error" class="mt-2" :message="error" />
    </div>
    <AppButton
      variant="primary"
      size="sm"
      :loading="opening"
      data-test="telegram-nudge-connect"
      @click="connect"
    >
      <Send :size="16" :stroke-width="1.75" aria-hidden="true" />
      {{ t('settings.telegram.connect') }}
    </AppButton>
    <button
      type="button"
      class="absolute top-2 right-2 grid size-11 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-glass-strong hover:text-fg"
      :aria-label="t('overview.telegramNudge.later')"
      data-test="telegram-nudge-later"
      @click="snooze"
    >
      <X :size="18" :stroke-width="1.75" />
    </button>
  </section>
</template>
