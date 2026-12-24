<script setup lang="ts">
import { computed } from 'vue'
import { formatRupiah } from '@/shared/lib/format'
import { useTweenedNumber } from '@/shared/lib/useTweenedNumber'

/** Rupiah amount that counts from its previous value; screen readers get the final value only. */
const props = withDefaults(defineProps<{ value: number; ms?: number }>(), { ms: 600 })
const tweened = useTweenedNumber(() => props.value, props.ms)
const exact = computed(() => formatRupiah(props.value))
</script>

<template>
  <span aria-hidden="true">{{ formatRupiah(tweened) }}</span><span class="sr-only">{{
    exact
  }}</span>
</template>
