<script setup lang="ts">
withDefaults(
  defineProps<{
    rounded?: 'control' | 'inner' | 'card' | 'full'
    /** On a solid lime/cyan surface: a dark placeholder instead of white glass. */
    onAccent?: boolean
  }>(),
  { rounded: 'control', onAccent: false },
)
const radius = {
  control: 'rounded-control',
  inner: 'rounded-inner',
  card: 'rounded-card',
  full: 'rounded-full',
}
</script>

<template>
  <div
    :class="['skeleton', onAccent ? 'bg-on-accent/10' : 'bg-glass-strong', radius[rounded]]"
    aria-hidden="true"
  />
</template>

<style scoped>
/* A faint neutral sheen sweeps across; static under reduced motion. */
.skeleton {
  position: relative;
  overflow: hidden;
  isolation: isolate;
}
.skeleton::after {
  content: '';
  position: absolute;
  inset: 0;
  background: linear-gradient(
    100deg,
    transparent 20%,
    color-mix(in srgb, var(--color-fg) 8%, transparent) 50%,
    transparent 80%
  );
  transform: translateX(-100%);
  animation: shimmer 1.6s var(--ease-out) infinite;
}
@keyframes shimmer {
  to {
    transform: translateX(100%);
  }
}
@media (prefers-reduced-motion: reduce) {
  .skeleton::after {
    animation: none;
    opacity: 0;
  }
}
</style>
