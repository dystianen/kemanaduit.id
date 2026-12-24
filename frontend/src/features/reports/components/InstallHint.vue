<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Download, X } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useInstallPrompt } from '@/shared/lib/useInstallPrompt'
import AppButton from '@/shared/ui/AppButton.vue'

/** Mobile-only nudge on the Overview; hidden for good once dismissed. */
const INSTALL_HINT_KEY = 'ct:install-hint-dismissed'

function readDismissed(): boolean {
  try {
    return localStorage.getItem(INSTALL_HINT_KEY) !== null
  } catch {
    return false
  }
}

const pwa = useInstallPrompt()
const { t } = useI18n()
const dismissed = ref(readDismissed())
const visible = computed(() => pwa.canInstall.value && !dismissed.value)

async function install() {
  try {
    await pwa.install()
  } catch {
    // The browser refused the prompt; the Settings card still offers it.
  }
}

function dismiss() {
  dismissed.value = true
  try {
    localStorage.setItem(INSTALL_HINT_KEY, String(Date.now()))
  } catch {
    // Storage disabled: hidden for this visit only.
  }
}
</script>

<template>
  <section
    v-if="visible"
    class="glass reveal flex items-center gap-3 rounded-inner py-2 pr-2 pl-4 md:hidden"
    :aria-label="t('pwa.hint.aria')"
    data-test="install-hint"
  >
    <p class="min-w-0 flex-1 text-sm text-fg-muted">{{ t('pwa.hint.text') }}</p>
    <AppButton size="sm" variant="primary" @click="install">
      <Download :size="16" :stroke-width="1.75" aria-hidden="true" />
      {{ t('pwa.hint.install') }}
    </AppButton>
    <button
      type="button"
      class="grid size-11 shrink-0 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-glass-strong hover:text-fg"
      :aria-label="t('pwa.hint.dismiss')"
      @click="dismiss"
    >
      <X :size="18" :stroke-width="1.75" />
    </button>
  </section>
</template>
