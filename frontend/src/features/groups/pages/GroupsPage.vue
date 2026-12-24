<script setup lang="ts">
import { Users } from 'lucide-vue-next'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <div class="dash-grid">
    <EmptyState
      class="col-span-full"
      title="Grup"
      description="Anggota dan undangan grup akan tampil di sini."
      :icon="Users"
    />
  </div>
</template>
