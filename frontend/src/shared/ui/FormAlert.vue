<script setup lang="ts">
import { CircleAlert } from 'lucide-vue-next'

defineProps<{ message: string }>()
</script>

<template>
  <p
    role="alert"
    class="flex items-start gap-2 rounded-control border border-expense/40 bg-expense/10 px-4 py-3 text-sm text-expense"
  >
    <CircleAlert class="mt-0.5 shrink-0" :size="18" :stroke-width="1.75" aria-hidden="true" />
    <span>{{ message }}</span>
  </p>
</template>
