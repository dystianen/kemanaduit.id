<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { RefreshCw } from 'lucide-vue-next'
import { ref } from 'vue'
import { useRegisterSW } from 'virtual:pwa-register/vue'
import AppButton from '@/shared/ui/AppButton.vue'

/** How often an open tab asks the server for a new service worker. */
const UPDATE_INTERVAL_MS = 60 * 60 * 1000
const { t } = useI18n()

const { needRefresh, updateServiceWorker } = useRegisterSW({
  onRegisteredSW(swUrl, registration) {
    if (!registration) return
    setInterval(async () => {
      if (registration.installing || !navigator.onLine) return
      try {
        // Skip the update check when the server (or the network) is down.
        const res = await fetch(swUrl, {
          cache: 'no-store',
          headers: { 'cache-control': 'no-cache' },
        })
        if (res.status === 200) await registration.update()
      } catch {
        // Offline or server down: try again next hour.
      }
    }, UPDATE_INTERVAL_MS)
  },
})

const reloading = ref(false)
function reload() {
  reloading.value = true
  // Activates the waiting worker; the plugin reloads the page once it takes control.
  void updateServiceWorker(true)
}
</script>

<template>
  <Transition name="pwa-update">
    <div
      v-if="needRefresh"
      role="status"
      aria-live="polite"
      class="surface-raised fixed inset-x-4 bottom-[calc(6.5rem+env(safe-area-inset-bottom))] z-[60] mx-auto flex max-w-sm items-center gap-3 rounded-inner py-2 pr-2 pl-4 md:top-auto md:right-6 md:bottom-6 md:left-auto md:mx-0 md:w-96 md:max-w-none"
      data-test="pwa-update"
    >
      <RefreshCw class="shrink-0 text-accent" :size="20" :stroke-width="1.75" aria-hidden="true" />
      <p class="min-w-0 flex-1 py-1.5 text-sm text-fg">{{ t('pwa.updateAvailable') }}</p>
      <AppButton size="sm" variant="primary" :loading="reloading" @click="reload">
        {{ t('pwa.reload') }}
      </AppButton>
    </div>
  </Transition>
</template>

<style scoped>
.pwa-update-enter-active {
  transition:
    transform var(--duration-slow) var(--ease-out),
    opacity var(--duration-base) var(--ease-out);
}
.pwa-update-enter-from {
  opacity: 0;
  transform: translateY(16px);
}
</style>
