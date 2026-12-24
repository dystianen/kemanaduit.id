<script setup lang="ts">
import { ArrowLeftRight } from 'lucide-vue-next'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <div class="dash-grid">
    <EmptyState
      class="col-span-full"
      title="Transaksi"
      description="Daftar transaksi akan tampil di sini."
      :icon="ArrowLeftRight"
    />
  </div>
</template>
