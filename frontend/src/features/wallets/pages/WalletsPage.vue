<script setup lang="ts">
import { WalletCards } from 'lucide-vue-next'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <div class="dash-grid">
    <EmptyState
      class="col-span-full"
      title="Kantong"
      description="Daftar kantong dan saldonya akan tampil di sini."
      :icon="WalletCards"
    />
  </div>
</template>
