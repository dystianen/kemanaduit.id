<script setup lang="ts">
import { LayoutGrid } from 'lucide-vue-next'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <div class="dash-grid">
    <EmptyState
      class="col-span-full"
      title="Overview"
      description="Ringkasan keuangan grup akan tampil di sini."
      :icon="LayoutGrid"
    />
  </div>
</template>
