<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { CircleCheck, Download, Share, ShieldAlert, Smartphone } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useInstallPrompt } from '@/shared/lib/useInstallPrompt'
import AppButton from '@/shared/ui/AppButton.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useToast } from '@/shared/ui/useToast'

const pwa = useInstallPrompt()
const toast = useToast()
const { t } = useI18n()
const installing = ref(false)

type State = 'installed' | 'prompt' | 'ios' | 'insecure' | 'unsupported'
const state = computed<State>(() => {
  if (pwa.installed.value || pwa.isStandalone.value) return 'installed'
  if (pwa.canInstall.value) return 'prompt'
  if (pwa.isIos) return 'ios'
  return pwa.isSecure ? 'unsupported' : 'insecure'
})

async function install() {
  installing.value = true
  try {
    const outcome = await pwa.install()
    if (outcome === 'accepted') toast.success(t('pwa.card.installing'))
  } catch {
    toast.error(t('pwa.card.installFailed'))
  } finally {
    installing.value = false
  }
}
</script>

<template>
  <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="install-heading">
    <h2 id="install-heading" class="text-xl text-fg">{{ t('pwa.card.title') }}</h2>

    <div
      v-if="state === 'installed'"
      class="mt-4 flex items-center gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
      data-test="install-installed"
    >
      <span
        class="grid size-10 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
        aria-hidden="true"
      >
        <CircleCheck :size="18" :stroke-width="1.75" />
      </span>
      <p class="text-sm text-fg">{{ t('pwa.card.installed') }}</p>
    </div>

    <template v-else-if="state === 'prompt'">
      <p class="mt-1 text-sm text-fg-muted" data-test="install-prompt">
        {{ t('pwa.card.promptDesc') }}
      </p>
      <AppButton
        class="mt-4"
        variant="primary"
        :loading="installing"
        data-test="install-button"
        @click="install"
      >
        <Download :size="18" :stroke-width="1.75" aria-hidden="true" />
        {{ t('pwa.card.button') }}
      </AppButton>
    </template>

    <template v-else-if="state === 'ios'">
      <p class="mt-1 text-sm text-fg-muted">
        {{ t('pwa.card.iosDesc') }}
      </p>
      <ol class="mt-4 flex flex-col gap-2 text-sm text-fg" data-test="install-ios">
        <li class="flex items-start gap-3">
          <Share
            class="mt-0.5 shrink-0 text-accent"
            :size="18"
            :stroke-width="1.75"
            aria-hidden="true"
          />
          <span>{{ t('pwa.card.iosStep1') }}</span>
        </li>
        <li class="flex items-start gap-3">
          <Smartphone
            class="mt-0.5 shrink-0 text-accent"
            :size="18"
            :stroke-width="1.75"
            aria-hidden="true"
          />
          <span>{{ t('pwa.card.iosStep2') }}</span>
        </li>
        <li class="flex items-start gap-3">
          <CircleCheck
            class="mt-0.5 shrink-0 text-accent"
            :size="18"
            :stroke-width="1.75"
            aria-hidden="true"
          />
          <span>{{ t('pwa.card.iosStep3') }}</span>
        </li>
      </ol>
    </template>

    <p
      v-else-if="state === 'insecure'"
      class="mt-3 flex items-start gap-3 text-sm text-fg-muted"
      data-test="install-insecure"
    >
      <ShieldAlert
        class="mt-0.5 shrink-0 text-fg-subtle"
        :size="18"
        :stroke-width="1.75"
        aria-hidden="true"
      />
      <span>{{ t('pwa.card.insecure') }}</span>
    </p>

    <p v-else class="mt-1 text-sm text-fg-muted" data-test="install-unsupported">
      {{ t('pwa.card.unsupported') }}
    </p>
  </GlassCard>
</template>
