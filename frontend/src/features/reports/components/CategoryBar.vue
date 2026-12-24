<script setup lang="ts">
import {
  BarElement,
  CategoryScale,
  Chart as ChartJS,
  LinearScale,
  Tooltip,
  type ChartData,
  type ChartOptions,
} from 'chart.js'
import { computed } from 'vue'
import { Bar } from 'vue-chartjs'
import type { CategoryTotal } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { token } from '@/shared/lib/color'
import { tooltipTheme } from './chartTheme'

ChartJS.register(BarElement, LinearScale, CategoryScale, Tooltip)

/** Horizontal bars, one per category (e.g. income sources). */
const props = defineProps<{
  items: CategoryTotal[]
  /** One colour per item (same order), computed by the page so legends match. */
  colors: string[]
  label: string
}>()

const data = computed<ChartData<'bar'>>(() => ({
  labels: props.items.map((c) => c.name),
  datasets: [
    {
      data: props.items.map((c) => c.total),
      backgroundColor: props.colors,
      borderRadius: 999,
      borderSkipped: false,
      barThickness: 14,
    },
  ],
}))

const options = computed<ChartOptions<'bar'>>(() => {
  const font = { family: token('font-sans'), size: 12 }
  return {
    indexAxis: 'y',
    responsive: true,
    maintainAspectRatio: false,
    animation: window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ? false : undefined,
    scales: {
      x: { display: false, beginAtZero: true, grid: { display: false } },
      y: {
        grid: { display: false },
        border: { display: false },
        ticks: { color: token('color-fg-muted'), font },
      },
    },
    plugins: {
      legend: { display: false },
      tooltip: {
        ...tooltipTheme(),
        callbacks: { label: (item) => formatRupiah(Number(item.raw)) },
      },
    },
  }
})

/** 44 px per bar keeps rows readable without scrolling. */
const height = computed(() => `${Math.max(1, props.items.length) * 44 + 8}px`)
</script>

<template>
  <div class="relative w-full" :style="{ height }" role="img" :aria-label="label">
    <Bar :data="data" :options="options" />
  </div>
</template>
