<script setup lang="ts">
import { defineAsyncComponent } from 'vue'
import Toast from '@/shared/ui/Toast.vue'

// Lazy: keeps workbox-window and the update card out of the entry chunk.
const PwaUpdater = defineAsyncComponent(() => import('./PwaUpdater.vue'))
</script>

<template>
  <RouterView />
  <Toast />
  <PwaUpdater />
</template>
