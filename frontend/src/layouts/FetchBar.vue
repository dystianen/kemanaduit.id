<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useIsFetching } from '@tanstack/vue-query'
import { onBeforeUnmount, ref, watch } from 'vue'

/**
 * Thin lime progress line at the very top while data refreshes in the background (returning to
 * the app, pull to refresh, after saving). Content stays fully visible meanwhile; the line only
 * appears if a fetch takes longer than SHOW_AFTER_MS, so fast responses never flash.
 */
const SHOW_AFTER_MS = 300
const { t } = useI18n()
const fetching = useIsFetching()
const visible = ref(false)
let timer: ReturnType<typeof setTimeout> | undefined

watch(
  () => fetching.value > 0,
  (busy) => {
    clearTimeout(timer)
    if (busy) timer = setTimeout(() => (visible.value = true), SHOW_AFTER_MS)
    else visible.value = false
  },
  { immediate: true },
)
onBeforeUnmount(() => clearTimeout(timer))
</script>

<template>
  <div
    :class="[
      'fetch-bar pointer-events-none fixed inset-x-0 top-[env(safe-area-inset-top)] z-50 h-0.5',
      visible && 'is-visible',
    ]"
    role="progressbar"
    :aria-label="t('nav.refreshing')"
    :aria-hidden="!visible"
  >
    <span class="fetch-bar-run" />
  </div>
</template>

<style scoped>
.fetch-bar {
  overflow: hidden;
  opacity: 0;
  transition: opacity var(--duration-base) var(--ease-out);
}
.fetch-bar.is-visible {
  opacity: 1;
}
.fetch-bar-run {
  position: absolute;
  inset-block: 0;
  width: 40%;
  border-radius: 9999px;
  background: var(--color-accent);
  box-shadow: 0 0 12px color-mix(in srgb, var(--color-accent) 60%, transparent);
  animation: run 1.1s var(--ease-out) infinite;
}
@keyframes run {
  from {
    transform: translateX(-100%);
  }
  to {
    transform: translateX(260%);
  }
}
@media (prefers-reduced-motion: reduce) {
  .fetch-bar-run {
    width: 100%;
    animation: none;
  }
}
</style>
