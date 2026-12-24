<script setup lang="ts">
import {
  CategoryScale,
  Chart as ChartJS,
  Filler,
  LinearScale,
  LineElement,
  PointElement,
  Tooltip,
  type ChartData,
  type ChartOptions,
  type Plugin,
  type ScriptableContext,
} from 'chart.js'
import { computed, onMounted, ref } from 'vue'
import { Line } from 'vue-chartjs'
import type { DailyTotal } from '@/shared/api/types'
import { canvasColor, token, withAlpha } from '@/shared/lib/color'
import { formatDate, formatRupiah } from '@/shared/lib/format'
import { prefersReducedMotion } from '@/shared/lib/motion'
import { compactRupiah, toCumulative } from '../lib/series'
import { chartAnimation, faintGrid, tooltipDot, tooltipTheme } from './chartTheme'

ChartJS.register(LineElement, PointElement, LinearScale, CategoryScale, Filler, Tooltip)

/**
 * Cumulative spending of the current window (solid, filled) against the previous window
 * (dashed), aligned by day index on the current window's dates.
 */
const props = defineProps<{
  current: DailyTotal[]
  previous?: DailyTotal[] | null
  label: string
}>()

const reduced = prefersReducedMotion()
/** First paint is revealed by the CSS clip-path; Chart.js only tweens later data updates. */
const mounted = ref(false)
onMounted(() => requestAnimationFrame(() => (mounted.value = true)))

const labels = computed(() => props.current.map((p) => p.date))
const cumCurrent = computed(() => toCumulative(props.current).map((p) => p.total))
const cumPrevious = computed(() =>
  props.previous ? toCumulative(props.previous).map((p) => p.total) : null,
)

const shortDate = (iso: string) => formatDate(iso).replace(/ \d{4}$/, '')

/** 1 px vertical line at the active x (this chart only). */
const crosshair: Plugin<'line'> = {
  id: 'northstarCrosshair',
  beforeDatasetsDraw(chart) {
    const active = chart.tooltip?.getActiveElements() ?? []
    if (!active.length) return
    const x = Math.round(active[0].element.x) + 0.5
    const { top, bottom } = chart.chartArea
    const ctx = chart.ctx
    ctx.save()
    ctx.beginPath()
    ctx.moveTo(x, top)
    ctx.lineTo(x, bottom)
    ctx.lineWidth = 1
    ctx.strokeStyle = canvasColor(token('color-glass-border'))
    ctx.stroke()
    ctx.restore()
  },
}
const plugins = [crosshair]

const data = computed<ChartData<'line'>>(() => {
  const c1 = canvasColor(token('color-chart-1'))
  const c2 = canvasColor(token('color-chart-2'))
  const bg = canvasColor(token('color-bg'))
  const datasets: ChartData<'line'>['datasets'] = [
    {
      label: 'Total s.d. hari ini',
      data: cumCurrent.value,
      borderColor: c1,
      borderWidth: 2.5,
      tension: 0.35,
      cubicInterpolationMode: 'monotone',
      pointRadius: 0,
      pointHoverRadius: 4.5,
      pointHoverBackgroundColor: c1,
      pointHoverBorderColor: bg,
      pointHoverBorderWidth: 2,
      fill: 'origin',
      backgroundColor: (ctx: ScriptableContext<'line'>) => {
        const area = ctx.chart.chartArea
        if (!area) return withAlpha(c1, 0.12)
        const g = ctx.chart.ctx.createLinearGradient(0, area.top, 0, area.bottom)
        g.addColorStop(0, withAlpha(c1, 0.26))
        g.addColorStop(1, withAlpha(c1, 0))
        return g
      },
      order: 0,
    },
  ]
  if (cumPrevious.value)
    datasets.push({
      label: 'Periode lalu',
      data: cumPrevious.value.slice(0, labels.value.length),
      borderColor: c2,
      backgroundColor: c2,
      borderWidth: 1.5,
      borderDash: [4, 4],
      tension: 0.35,
      cubicInterpolationMode: 'monotone',
      pointRadius: 0,
      pointHoverRadius: 3.5,
      pointHoverBackgroundColor: c2,
      pointHoverBorderColor: bg,
      pointHoverBorderWidth: 2,
      fill: false,
      order: 1,
    })
  return { labels: labels.value, datasets }
})

const options = computed<ChartOptions<'line'>>(() => {
  const subtle = canvasColor(token('color-fg-subtle'))
  const font = { family: token('font-sans'), size: 11 }
  const c1 = canvasColor(token('color-chart-1'))
  const c2 = canvasColor(token('color-chart-2'))
  const theme = tooltipTheme()
  return {
    responsive: true,
    maintainAspectRatio: false,
    animation: mounted.value ? chartAnimation() : false,
    interaction: { mode: 'index', intersect: false },
    layout: { padding: { top: 6, right: 4 } },
    scales: {
      x: {
        grid: { display: false },
        border: { display: false },
        ticks: {
          color: subtle,
          font,
          maxRotation: 0,
          autoSkip: true,
          autoSkipPadding: 12,
          maxTicksLimit: 5,
          callback: (_v, i) => shortDate(labels.value[i] ?? ''),
        },
      },
      y: {
        min: 0,
        beginAtZero: true,
        // An all-zero range would otherwise get 0…1 ticks.
        suggestedMax: 100_000,
        grid: { color: faintGrid(), drawTicks: false },
        border: { display: false },
        ticks: {
          color: subtle,
          font,
          padding: 8,
          maxTicksLimit: 3,
          callback: (v) => compactRupiah(Number(v)),
        },
      },
    },
    plugins: {
      legend: { display: false },
      tooltip: {
        ...theme,
        callbacks: {
          title: (items) => formatDate(labels.value[items[0]?.dataIndex ?? 0] ?? ''),
          label: (item) => {
            const i = item.dataIndex
            if (item.datasetIndex === 0)
              return [
                `Total s.d. hari ini: ${formatRupiah(cumCurrent.value[i] ?? 0)}`,
                `Hari ini: ${formatRupiah(props.current[i]?.total ?? 0)}`,
              ]
            return `Periode lalu: ${formatRupiah(cumPrevious.value?.[i] ?? 0)}`
          },
          labelColor: (item) => tooltipDot(item.datasetIndex === 0 ? c1 : c2).labelColor(),
          labelPointStyle: tooltipDot(c1).labelPointStyle,
        },
      },
    },
  }
})
</script>

<template>
  <div
    :class="['relative h-full w-full', reduced ? '' : 'trend-reveal']"
    role="img"
    :aria-label="label"
  >
    <Line :data="data" :options="options" :plugins="plugins" />
  </div>
</template>

<style scoped>
.trend-reveal {
  animation: trend-reveal 700ms var(--ease-out) both;
}

@keyframes trend-reveal {
  from {
    clip-path: inset(0 100% 0 0);
  }
  to {
    clip-path: inset(0 0 0 0);
  }
}
</style>
