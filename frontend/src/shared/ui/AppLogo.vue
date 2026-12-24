<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 40 })
</script>

<template>
  <span
    class="grid shrink-0 place-items-center rounded-[30%] bg-accent text-bg shadow-accent"
    :style="{ width: `${size}px`, height: `${size}px` }"
    aria-hidden="true"
  >
    <!-- Northstar: a four-point star with a longer north ray, plus a small companion star. -->
    <svg :width="size * 0.6" :height="size * 0.6" viewBox="0 0 24 24" fill="none">
      <path
        d="M11 1.5c.45 5.6 2.4 8.3 7.5 9.5-5.1 1.2-7.05 3.9-7.5 9.5-.45-5.6-2.4-8.3-7.5-9.5 5.1-1.2 7.05-3.9 7.5-9.5Z"
        fill="currentColor"
      />
      <path
        d="M19.5 15.5c.2 1.9.8 2.8 2.5 3.2-1.7.4-2.3 1.3-2.5 3.2-.2-1.9-.8-2.8-2.5-3.2 1.7-.4 2.3-1.3 2.5-3.2Z"
        fill="currentColor"
        opacity="0.7"
      />
    </svg>
  </span>
</template>
