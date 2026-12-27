<script setup lang="ts">
import { computed } from 'vue'
import { formatRupiah, formatRupiahShort } from '@/shared/lib/format'
import { useTweenedNumber } from '@/shared/lib/useTweenedNumber'

/**
 * Rupiah amount that counts from its previous value; screen readers (and the hover title) get
 * the exact final value. `short` (default) writes large amounts as `Rp11,12 jt`.
 */
const props = withDefaults(defineProps<{ value: number; ms?: number; short?: boolean }>(), {
  ms: 600,
  short: true,
})
const tweened = useTweenedNumber(() => props.value, props.ms)
const exact = computed(() => formatRupiah(props.value))
const shown = computed(() =>
  props.short ? formatRupiahShort(tweened.value) : formatRupiah(tweened.value),
)
</script>

<template>
  <span aria-hidden="true" :title="shown === exact ? undefined : exact">{{ shown }}</span
  ><span class="sr-only">{{ exact }}</span>
</template>
