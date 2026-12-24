<script setup lang="ts">
import Skeleton from './Skeleton.vue'

withDefaults(
  defineProps<{
    label: string
    /** Already formatted value, e.g. `formatRupiah(n)` or a count. */
    value: string | number
    /** Colour of the value accent and the bottom strip. */
    tone?: 'income' | 'expense' | 'accent' | 'chart' | 'neutral'
    /** Optional secondary line, e.g. "+12% vs bulan lalu". */
    delta?: string
    deltaTone?: 'up' | 'down' | 'neutral'
    loading?: boolean
  }>(),
  { tone: 'neutral', delta: undefined, deltaTone: 'neutral', loading: false },
)

const strips = {
  income: 'bg-income',
  expense: 'bg-expense',
  accent: 'bg-accent',
  chart: 'bg-chart-1',
  neutral: 'bg-fg-subtle',
}
const deltas = { up: 'text-income', down: 'text-expense', neutral: 'text-fg-subtle' }
</script>

<template>
  <div
    class="@container relative flex min-w-0 flex-col gap-2 overflow-hidden rounded-inner bg-glass p-3.5 md:p-5"
  >
    <span class="truncate text-[13px] font-medium text-fg-muted">{{ label }}</span>
    <Skeleton v-if="loading" class="h-8 w-3/4" />
    <span
      v-else
      class="font-display text-[clamp(0.875rem,10cqi,1.75rem)] leading-tight font-semibold tracking-tight text-fg tabular-nums [overflow-wrap:anywhere]"
    >
      {{ value }}
    </span>
    <span v-if="delta && !loading" :class="['text-xs font-medium', deltas[deltaTone]]">
      {{ delta }}
    </span>
    <span :class="['mt-1 h-1 w-10 rounded-full', strips[tone]]" aria-hidden="true" />
  </div>
</template>
