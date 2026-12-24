<script setup lang="ts">
import { Tags } from 'lucide-vue-next'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <div class="dash-grid">
    <EmptyState
      class="col-span-full"
      title="Kategori"
      description="Daftar kategori akan tampil di sini."
      :icon="Tags"
    />
  </div>
</template>
