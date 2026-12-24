<script setup lang="ts">
import { ArcElement, Chart as ChartJS, Tooltip, type ChartData, type ChartOptions } from 'chart.js'
import { computed } from 'vue'
import { Doughnut } from 'vue-chartjs'
import type { CategoryTotal } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { token } from '@/shared/lib/color'
import { chartAnimation, tooltipTheme } from './chartTheme'

ChartJS.register(ArcElement, Tooltip)

const props = defineProps<{
  items: CategoryTotal[]
  /** One colour per item (same order), computed by the page so legends match. */
  colors: string[]
  centerLabel: string
}>()

const total = computed(() => props.items.reduce((s, c) => s + c.total, 0))
const pct = (n: number) =>
  total.value
    ? `${((n / total.value) * 100).toLocaleString('id-ID', { maximumFractionDigits: 1 })}%`
    : '0%'
const data = computed<ChartData<'doughnut'>>(() => ({
  labels: props.items.map((c) => c.name),
  datasets: [
    {
      data: props.items.map((c) => c.total),
      backgroundColor: props.colors,
      borderColor: token('color-bg'),
      borderWidth: 3,
      borderRadius: 8,
      hoverOffset: 6,
      spacing: 2,
    },
  ],
}))

const options = computed<ChartOptions<'doughnut'>>(() => ({
  responsive: true,
  maintainAspectRatio: false,
  cutout: '72%',
  // The ring sweeps round and grows from the centre on first draw.
  animation: chartAnimation({ animateRotate: true, animateScale: true }),
  layout: { padding: 6 },
  plugins: {
    legend: { display: false },
    tooltip: {
      ...tooltipTheme(),
      callbacks: {
        label: (item) =>
          `${item.label}: ${formatRupiah(Number(item.raw))} (${pct(Number(item.raw))})`,
      },
    },
  },
}))
</script>

<template>
  <div class="flex flex-col items-center gap-6 sm:flex-row sm:items-center sm:gap-8">
    <div
      class="relative size-[220px] max-w-full shrink-0"
      role="img"
      :aria-label="`${centerLabel}: ${formatRupiah(total)}`"
    >
      <Doughnut :data="data" :options="options" />
      <div class="pointer-events-none absolute inset-0 grid place-items-center text-center">
        <div>
          <p class="text-xs font-medium text-fg-muted">{{ centerLabel }}</p>
          <p class="mt-1 font-display text-lg font-semibold text-fg tabular-nums">
            {{ formatRupiah(total) }}
          </p>
        </div>
      </div>
    </div>
    <ul class="flex w-full min-w-0 flex-1 flex-col gap-1">
      <li
        v-for="(c, i) in items"
        :key="c.category_id ?? 'none'"
        class="flex min-w-0 items-center gap-3 rounded-control px-2 py-2"
      >
        <span
          class="size-2.5 shrink-0 rounded-full"
          :style="{ backgroundColor: colors[i] }"
          aria-hidden="true"
        />
        <span class="shrink-0 text-base" aria-hidden="true">{{ c.icon }}</span>
        <span class="min-w-0 flex-1 truncate text-sm text-fg">{{ c.name }}</span>
        <span class="shrink-0 text-xs text-fg-subtle tabular-nums">{{ pct(c.total) }}</span>
        <span class="shrink-0 text-sm font-semibold text-fg tabular-nums">
          {{ formatRupiah(c.total) }}
        </span>
      </li>
    </ul>
  </div>
</template>
