<script setup lang="ts">
import AppBackground from './AppBackground.vue'
</script>

<template>
  <AppBackground />
  <main
    class="flex min-h-dvh items-center justify-center px-4 pt-[max(2rem,env(safe-area-inset-top))] pb-[max(2rem,env(safe-area-inset-bottom))]"
  >
    <div class="w-full max-w-md">
      <slot />
    </div>
  </main>
</template>
