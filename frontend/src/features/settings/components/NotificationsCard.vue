<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Bell, BellOff, CircleCheck, Send } from 'lucide-vue-next'
import { computed, watch } from 'vue'
import { useAppConfig } from '@/features/auth/api'
import { ApiError } from '@/shared/api/client'
import AppButton from '@/shared/ui/AppButton.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useToast } from '@/shared/ui/useToast'
import { usePush } from '../lib/push'

const config = useAppConfig()
const toast = useToast()
const { t } = useI18n()
const publicKey = computed(() => config.data.value?.vapid_public_key)
const push = usePush(() => publicKey.value)

// The key arrives with /api/config, possibly after mount.
watch(publicKey, () => void push.refresh(), { immediate: true })

async function enable() {
  try {
    await push.enable()
    if (push.state.value === 'on') toast.success(t('settings.push.enabled'))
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
  </GlassCard>
</template>
