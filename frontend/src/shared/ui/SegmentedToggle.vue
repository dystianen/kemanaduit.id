<script setup lang="ts" generic="T extends string">
/** Pill-shaped two-or-more option switch (same look as `KindToggle`). */
defineProps<{ label: string; options: { value: T; label: string }[] }>()
const model = defineModel<T>({ required: true })
</script>

<template>
  <div class="glass flex rounded-full p-1" role="group" :aria-label="label">
    <button
      v-for="o in options"
      :key="o.value"
      type="button"
      :data-test="`option-${o.value}`"
      :aria-pressed="model === o.value"
      :class="[
        'h-11 min-w-0 flex-1 truncate rounded-full px-3 text-sm font-semibold transition-colors',
        model === o.value ? 'bg-fg text-on-accent' : 'text-fg-muted hover:text-fg',
      ]"
      @click="model = o.value"
    >
      {{ o.label }}
    </button>
  </div>
</template>
