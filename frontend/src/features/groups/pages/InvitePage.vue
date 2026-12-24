<script setup lang="ts">
import { MailOpen } from 'lucide-vue-next'
import PublicLayout from '@/layouts/PublicLayout.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
</script>

<template>
  <PublicLayout>
    <EmptyState
      title="Undangan Grup"
      description="Detail undangan akan tampil di sini."
      :icon="MailOpen"
    />
  </PublicLayout>
</template>
