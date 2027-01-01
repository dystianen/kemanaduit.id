<script setup lang="ts">
import { defineAsyncComponent, watchEffect } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import Toast from '@/shared/ui/Toast.vue'

// Lazy: keeps workbox-window and the update card out of the entry chunk.
const PwaUpdater = defineAsyncComponent(() => import('./PwaUpdater.vue'))

const route = useRoute()
const { t } = useI18n()
// Follows both navigation and language switches.
watchEffect(() => {
  const key = route.meta.titleKey
  if (route.meta.documentTitle) document.title = route.meta.documentTitle
  else if (route.meta.fullTitleKey) document.title = t(route.meta.fullTitleKey)
  else document.title = key ? `${t(key)} · kemanaduit.id` : 'kemanaduit.id'
})
</script>

<template>
  <RouterView />
  <Toast />
  <PwaUpdater />
</template>
