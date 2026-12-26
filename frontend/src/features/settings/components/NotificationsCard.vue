<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Bell, BellOff, CircleCheck, Send } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { authApi, useAppConfig } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { NotifyVia } from '@/shared/api/types'
import AppButton from '@/shared/ui/AppButton.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import SegmentedToggle from '@/shared/ui/SegmentedToggle.vue'
import { useToast } from '@/shared/ui/useToast'
import { usePush } from '../lib/push'

const config = useAppConfig()
const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const publicKey = computed(() => config.data.value?.vapid_public_key)
const push = usePush(() => publicKey.value)

// The key arrives with /api/config, possibly after mount.
watch(publicKey, () => void push.refresh(), { immediate: true })

/** With Telegram linked, reminders could arrive twice: let the user pick where they go. */
const askVia = computed(() => push.state.value === 'on' && !!session.me?.telegram_linked)
const savingVia = ref(false)
const via = computed<NotifyVia>({
  get: () => session.me?.notify_via ?? 'telegram',
  set: (v) => void saveVia(v),
})
const viaOptions = computed(() => [
  { value: 'telegram' as const, label: t('settings.push.viaTelegram') },
  { value: 'push' as const, label: t('settings.push.viaPush') },
  { value: 'both' as const, label: t('settings.push.viaBoth') },
])

async function saveVia(v: NotifyVia): Promise<boolean> {
  if (savingVia.value || v === via.value) return false
  savingVia.value = true
  try {
    session.setMe(await authApi.patchMe({ notify_via: v }))
    return true
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('settings.push.viaFailed'))
    return false
  } finally {
    savingVia.value = false
  }
}

async function enable() {
  try {
    await push.enable()
    if (push.state.value !== 'on') return
    // Turning push on next to Telegram: switch reminders over so they don't arrive twice.
    if (session.me?.telegram_linked && via.value === 'telegram' && (await saveVia('push')))
      toast.success(t('settings.push.viaSwitched'))
    else toast.success(t('settings.push.enabled'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('settings.push.failed'))
  }
}

async function disable() {
  try {
    await push.disable()
    toast.success(t('settings.push.disabled'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('settings.push.failed'))
  }
}

async function test() {
  try {
    const { sent } = await push.test()
    if (sent > 0) toast.success(t('settings.push.testSent'))
    else toast.error(t('settings.push.testNone'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('settings.push.failed'))
  }
}
</script>

<template>
  <GlassCard
    v-if="publicKey"
    as="section"
    padding="none"
    class="p-5 md:p-6"
    aria-labelledby="push-heading"
    data-test="push-card"
  >
    <h2 id="push-heading" class="text-xl text-fg">{{ t('settings.push.title') }}</h2>
    <p class="mt-1 text-sm text-fg-muted">{{ t('settings.push.desc') }}</p>

    <div
      v-if="push.state.value === 'on'"
      class="mt-4 flex flex-wrap items-center gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
      data-test="push-on"
    >
      <span
        class="grid size-10 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
        aria-hidden="true"
      >
        <CircleCheck :size="18" :stroke-width="1.75" />
      </span>
      <p class="min-w-0 flex-1 text-sm text-fg">{{ t('settings.push.on') }}</p>
      <div class="flex gap-2">
        <AppButton size="sm" variant="ghost" data-test="push-test" @click="test">
          <Send :size="16" :stroke-width="1.75" aria-hidden="true" />
          {{ t('settings.push.test') }}
        </AppButton>
        <AppButton
          size="sm"
          variant="ghost"
          :loading="push.busy.value"
          data-test="push-disable"
          @click="disable"
        >
          <BellOff :size="16" :stroke-width="1.75" aria-hidden="true" />
          {{ t('settings.push.disable') }}
        </AppButton>
      </div>
    </div>

    <AppButton
      v-else-if="push.state.value === 'off'"
      class="mt-4"
      variant="primary"
      :loading="push.busy.value"
      data-test="push-enable"
      @click="enable"
    >
      <Bell :size="16" :stroke-width="1.75" aria-hidden="true" />
      {{ t('settings.push.enable') }}
    </AppButton>

    <p v-else class="mt-4 text-sm text-fg-muted" role="status" data-test="push-unavailable">
      {{
        push.state.value === 'denied'
          ? t('settings.push.denied')
          : push.state.value === 'needs-install'
            ? t('settings.push.needsInstall')
            : t('settings.push.unsupported')
      }}
    </p>
    <div v-if="askVia" class="mt-4" data-test="push-via">
      <p class="mb-2 text-sm font-semibold text-fg">{{ t('settings.push.viaLabel') }}</p>
      <SegmentedToggle
        v-model="via"
        :label="t('settings.push.viaLabel')"
        :options="viaOptions"
        :aria-busy="savingVia || undefined"
      />
      <p class="mt-2 text-xs text-fg-subtle" aria-live="polite">
        {{ t(`settings.push.viaHint.${via}`) }}
      </p>
    </div>
  </GlassCard>
</template>
