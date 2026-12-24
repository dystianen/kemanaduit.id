<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 40 })
</script>

<template>
  <span
    class="glass-strong grid shrink-0 place-items-center rounded-[30%] text-accent"
    :style="{ width: `${size}px`, height: `${size}px` }"
    aria-hidden="true"
  >
    <!-- Kemanaduit: a map pin ("kemana", where) holding a rupiah coin ("duit", money). -->
    <svg :width="size * 0.66" :height="size * 0.66" viewBox="0 0 24 24" fill="none">
      <path
        fill="currentColor"
        fill-rule="evenodd"
        d="M12 23s-8.5-7.4-8.5-14a8.5 8.5 0 0 1 17 0c0 6.6-8.5 14-8.5 14Zm0-8.6a5.4 5.4 0 1 0 0-10.8 5.4 5.4 0 0 0 0 10.8Z"
      />
      <g stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round">
        <path d="M8.9 11.2V6.8h1.6a1.35 1.35 0 0 1 0 2.7H8.9m1.5 0 1.1 1.7" />
        <path d="M13 8.3v4.4" />
        <circle cx="14.25" cy="9.75" r="1.3" />
      </g>
    </svg>
  </span>
</template>
