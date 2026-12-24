<script setup lang="ts">
import { computed } from 'vue'
import AnimatedAmount from './AnimatedAmount.vue'
import Skeleton from './Skeleton.vue'

const props = withDefaults(
  defineProps<{
    label: string
    /** Already formatted value, e.g. a count. Ignored when `amount` is set. */
    value?: string | number
    /** Rupiah amount; counts from its previous value when it changes. */
    amount?: number
    /** Surface: frosted glass, or a solid lime / cyan highlight tile with dark text. */
    tone?: 'glass' | 'lime' | 'cyan'
    /** Colour of the small accent strip under the value (glass tiles only). */
    strip?: 'income' | 'expense' | 'accent' | 'chart' | 'neutral'
    /** Optional secondary line, e.g. "+12% vs bulan lalu". */
    delta?: string
    deltaTone?: 'up' | 'down' | 'neutral'
    loading?: boolean
  }>(),
  {
    value: '',
    amount: undefined,
    tone: 'glass',
    strip: 'neutral',
    delta: undefined,
    deltaTone: 'neutral',
    loading: false,
  },
)

const surfaces = {
  glass: 'bg-glass text-fg',
  lime: 'bg-accent text-on-accent',
  cyan: 'bg-accent-2 text-on-accent',
}
const strips = {
  income: 'bg-income',
  expense: 'bg-expense',
  accent: 'bg-accent',
  chart: 'bg-chart-1',
  neutral: 'bg-fg-subtle',
}
const deltas = { up: 'text-income', down: 'text-expense', neutral: 'text-fg-subtle' }

const solid = computed(() => props.tone !== 'glass')
</script>

<template>
  <div
    data-test="stat-card"
    :data-tone="tone"
    :class="[
      '@container relative flex min-w-0 flex-col gap-2 overflow-hidden rounded-inner p-3.5 md:p-5',
      surfaces[tone],
    ]"
  >
    <span
      :class="['truncate text-[13px] font-medium', solid ? 'text-on-accent/70' : 'text-fg-muted']"
      >{{ label }}</span
    >
    <Skeleton v-if="loading" :on-accent="solid" class="h-8 w-3/4" />
    <span
      v-else
      class="font-display text-[clamp(0.875rem,10cqi,1.75rem)] leading-tight font-semibold tracking-tight tabular-nums [overflow-wrap:anywhere]"
    >
      <AnimatedAmount v-if="amount != null" :value="amount" />
      <template v-else>{{ value }}</template>
    </span>
    <span
      v-if="delta && !loading"
      :class="['text-xs font-medium', solid ? 'text-on-accent/70' : deltas[deltaTone]]"
    >
      {{ delta }}
    </span>
    <span
      v-if="!solid"
      data-test="stat-strip"
      :class="['mt-1 h-1 w-10 rounded-full', strips[strip]]"
      aria-hidden="true"
    />
  </div>
</template>
