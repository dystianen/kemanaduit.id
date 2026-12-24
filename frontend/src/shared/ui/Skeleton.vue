<script setup lang="ts">
withDefaults(defineProps<{ rounded?: 'control' | 'inner' | 'card' | 'full' }>(), {
  rounded: 'control',
})
const radius = {
  control: 'rounded-control',
  inner: 'rounded-inner',
  card: 'rounded-card',
  full: 'rounded-full',
}
</script>

<template>
  <div :class="['animate-pulse bg-glass-strong', radius[rounded]]" aria-hidden="true" />
</template>
