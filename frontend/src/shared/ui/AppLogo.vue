<script setup lang="ts">
import { useId } from 'vue'

withDefaults(defineProps<{ size?: number }>(), { size: 40 })
const maskId = `logo-cut-${useId()}`
</script>

<template>
  <span
    class="glass-strong grid shrink-0 place-items-center rounded-[30%] text-accent"
    :style="{ width: `${size}px`, height: `${size}px` }"
    aria-hidden="true"
  >
    <!-- Kemanaduit: a map pin ("kemana", where) with a compass needle and an orbit around it. -->
    <svg :width="size * 0.72" :height="size * 0.72" viewBox="0 0 24 24" fill="none">
      <defs>
        <!-- Cut a gap where the front of the orbit crosses the pin, and the needle's pivot. -->
        <mask :id="maskId" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24">
          <rect width="24" height="24" fill="white" />
          <path
            d="M22.4 12.5A10.4 3.5 0 0 1 1.6 12.5"
            transform="rotate(-24 12 12.5)"
            stroke="black"
            stroke-width="2.6"
            stroke-linecap="round"
          />
          <circle cx="12" cy="10.5" r="0.8" fill="black" />
        </mask>
      </defs>
      <g
        stroke="currentColor"
        stroke-width="1.3"
        stroke-linecap="round"
        transform="rotate(-24 12 12.5)"
      >
        <path d="M1.6 12.5A10.4 3.5 0 0 1 22.4 12.5" stroke-opacity="0.45" />
      </g>
      <g fill="currentColor" :mask="`url(#${maskId})`">
        <path
          fill-rule="evenodd"
          d="M12 22.6s-7.4-6.3-7.4-12.1a7.4 7.4 0 0 1 14.8 0c0 5.8-7.4 12.1-7.4 12.1Zm0-7a5.1 5.1 0 1 0 0-10.2 5.1 5.1 0 0 0 0 10.2Z"
        />
        <circle cx="12" cy="10.5" r="4.2" fill-opacity="0.14" />
        <g transform="rotate(40 12 10.5)">
          <path d="M12 5.9 13.6 10.5h-3.2Z" />
          <path d="M12 15.1 10.4 10.5h3.2Z" fill-opacity="0.45" />
        </g>
      </g>
      <path
        d="M22.4 12.5A10.4 3.5 0 0 1 1.6 12.5"
        transform="rotate(-24 12 12.5)"
        stroke="currentColor"
        stroke-width="1.3"
        stroke-linecap="round"
      />
    </svg>
  </span>
</template>
