<script setup lang="ts">
withDefaults(
  defineProps<{
    strong?: boolean
    padding?: 'none' | 'sm' | 'md' | 'lg'
    as?: string
  }>(),
  { strong: false, padding: 'md', as: 'section' },
)

const paddings = {
  none: '',
  sm: 'p-4',
  md: 'p-5 md:p-6',
  lg: 'p-6 md:p-8',
}
</script>

<template>
  <component
    :is="as"
    :class="['rounded-card', strong ? 'glass-strong' : 'glass', paddings[padding]]"
  >
    <slot />
  </component>
</template>
