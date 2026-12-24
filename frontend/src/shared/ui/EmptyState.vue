<script setup lang="ts">
import { Inbox } from 'lucide-vue-next'
import type { Component } from 'vue'
import GlassCard from './GlassCard.vue'

withDefaults(
  defineProps<{
    title: string
    description?: string
    icon?: Component
  }>(),
  { description: undefined, icon: () => Inbox },
)
</script>

<template>
  <GlassCard padding="lg" class="flex flex-col items-center gap-4 py-12 text-center md:py-16">
    <div
      class="grid size-16 place-items-center rounded-inner border border-glass-border bg-glass-strong text-accent"
      aria-hidden="true"
    >
      <component :is="icon" :size="28" :stroke-width="1.75" />
    </div>
    <div class="max-w-sm">
      <h2 class="text-xl text-fg">{{ title }}</h2>
      <p v-if="description" class="mt-2 text-[15px] leading-relaxed text-fg-muted">
        {{ description }}
      </p>
    </div>
    <div v-if="$slots.default" class="mt-2 flex flex-wrap justify-center gap-3">
      <slot />
    </div>
  </GlassCard>
</template>
