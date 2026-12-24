<script setup lang="ts">
import { ChartPie } from 'lucide-vue-next'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <div class="dash-grid">
    <EmptyState
      class="col-span-full"
      title="Summary"
      description="Laporan per kategori akan tampil di sini."
      :icon="ChartPie"
    />
  </div>
</template>
