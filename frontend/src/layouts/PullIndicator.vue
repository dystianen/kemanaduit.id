<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { RefreshCw } from 'lucide-vue-next'
import { computed } from 'vue'
import { PULL_TRIGGER } from '@/shared/lib/usePullToRefresh'

const props = defineProps<{ distance: number; refreshing: boolean; dragging: boolean }>()
const { t } = useI18n()

const armed = computed(() => props.refreshing || props.distance >= PULL_TRIGGER)
/** The icon turns with the pull, a full turn at the trigger point. */
const rotation = computed(() => (props.distance / PULL_TRIGGER) * 300)
</script>

<template>
  <div
    class="pointer-events-none fixed inset-x-0 top-[calc(env(safe-area-inset-top)+0.75rem)] z-40 flex justify-center md:hidden"
    aria-hidden="true"
  >
    <div
      :class="[
        'pull grid size-10 place-items-center rounded-full border',
        armed
          ? 'border-transparent bg-accent text-on-accent'
          : 'border-glass-border bg-[color-mix(in_srgb,var(--color-bg)_88%,transparent)] text-fg-muted',
        dragging && 'pull-dragging',
      ]"
      :style="{
        transform: `translate3d(0, ${distance - 56}px, 0) scale(${Math.min(1, 0.6 + distance / 180)})`,
        opacity: Math.min(1, distance / 40),
      }"
    >
      <RefreshCw
        :class="refreshing && 'spin'"
        :size="18"
        :stroke-width="2"
        :style="refreshing ? undefined : { transform: `rotate(${rotation}deg)` }"
      />
    </div>
  </div>
  <span class="sr-only" role="status">{{ refreshing ? t('nav.pullRefreshing') : '' }}</span>
</template>

<style scoped>
.pull {
  transition:
    transform var(--duration-slow) var(--ease-spring),
    opacity var(--duration-base) var(--ease-out),
    background-color var(--duration-fast) var(--ease-out),
    color var(--duration-fast) var(--ease-out);
}
/* Follow the finger exactly while dragging; spring back only on release. */
.pull-dragging {
  transition:
    background-color var(--duration-fast) var(--ease-out),
    color var(--duration-fast) var(--ease-out);
}
.spin {
  animation: spin 800ms linear infinite;
}
@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
@media (prefers-reduced-motion: reduce) {
  .pull {
    transition: none;
  }
}
</style>
