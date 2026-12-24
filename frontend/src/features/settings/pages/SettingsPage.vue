<script setup lang="ts">
import { Settings } from 'lucide-vue-next'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <div class="dash-grid">
    <EmptyState
      class="col-span-full"
      title="Pengaturan"
      description="Profil dan preferensi akan tampil di sini."
      :icon="Settings"
    />
  </div>
</template>
