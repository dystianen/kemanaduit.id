<script setup lang="ts">
import { amountsHidden } from '@/shared/lib/privacy'
import {
  BarElement,
  CategoryScale,
  Chart as ChartJS,
  LinearScale,
  Tooltip,
  type ChartData,
  type ChartOptions,
  type Plugin,
} from 'chart.js'
import { computed } from 'vue'
import { Bar } from 'vue-chartjs'
import { currentLocale } from '@/shared/i18n'
import { canvasColor, token, withAlpha } from '@/shared/lib/color'
import { formatRupiah } from '@/shared/lib/format'
import { compactRupiah } from '../lib/series'
import { chartAnimation, faintGrid, tooltipDot, tooltipTheme } from './chartTheme'

ChartJS.register(BarElement, LinearScale, CategoryScale, Tooltip)

export interface BarPoint {
  /** Short axis label (`24`, `Jan`). */
  tick: string
  /** Tooltip title (`24 Des 2026`, `Januari 2026`). */
  title: string
  total: number
}

const props = defineProps<{ points: BarPoint[]; label: string }>()

/** Hovered bar index: it stays solid lime while the others dim to 0.4. */
let hovered = -1

/** Re-resolves bar colours when the hovered bar changes (including leaving the canvas). */
const hoverDim: Plugin<'bar'> = {
  id: 'kemanaduitHoverDim',
  afterEvent(chart, args) {
    const next = args.event.type === 'mouseout' ? -1 : (chart.getActiveElements()[0]?.index ?? -1)
    if (next === hovered) return
    hovered = next
    chart.update('none')
  },
}
const plugins = [hoverDim]

const data = computed<ChartData<'bar'>>(() => {
  const c = canvasColor(token('color-chart-1'))
  const dim = withAlpha(c, 0.4)
  return {
    labels: props.points.map((p) => p.tick),
    datasets: [
      {
        data: props.points.map((p) => p.total),
        backgroundColor: (ctx) => (hovered === -1 || ctx.dataIndex === hovered ? c : dim),
        hoverBackgroundColor: c,
        borderRadius: 6,
        borderSkipped: false,
        barPercentage: 0.6,
        categoryPercentage: 1,
      },
    ],
  }
})

const options = computed<ChartOptions<'bar'>>(() => {
  // Ticks and tooltips format amounts lazily: rebuild them when amounts are hidden or shown.
  void amountsHidden.value
  const subtle = canvasColor(token('color-fg-subtle'))
  const font = { family: token('font-sans'), size: 11 }
  const c = canvasColor(token('color-chart-1'))
  // Read here so a language switch rebuilds the options (and the tick labels).
  const lang = currentLocale()
  return {
    responsive: true,
    maintainAspectRatio: false,
    animation: chartAnimation(),
    interaction: { mode: 'index', intersect: false },
    scales: {
      x: {
        grid: { display: false },
        border: { display: false },
        ticks: {
          color: subtle,
          font,
          maxRotation: 0,
          autoSkip: true,
          autoSkipPadding: 10,
          maxTicksLimit: props.points.length > 12 ? 8 : 12,
        },
      },
      y: {
        min: 0,
        beginAtZero: true,
        suggestedMax: 100_000,
        grid: { color: faintGrid(), drawTicks: false },
        border: { display: false },
        ticks: {
          color: subtle,
          font,
          padding: 8,
          maxTicksLimit: 3,
          callback: (v) => compactRupiah(Number(v), lang),
        },
      },
    },
    plugins: {
      legend: { display: false },
      tooltip: {
        ...tooltipTheme(),
        displayColors: false,
        callbacks: {
          title: (items) => props.points[items[0]?.dataIndex ?? 0]?.title ?? '',
          label: (item) => formatRupiah(Number(item.raw)),
          ...tooltipDot(c),
        },
      },
    },
  }
})
</script>

<template>
  <div class="relative h-full w-full" role="img" :aria-label="label">
    <Bar :data="data" :options="options" :plugins="plugins" />
  </div>
</template>
