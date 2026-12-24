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
  type ScriptableContext,
} from 'chart.js'
import { computed } from 'vue'
import { Line } from 'vue-chartjs'
import type { DailyTotal } from '@/shared/api/types'
import { formatDate, formatRupiah } from '@/shared/lib/format'
import { token, withAlpha } from '@/shared/lib/color'
import { chartAnimation, tooltipTheme } from './chartTheme'
import { prefersReducedMotion } from '@/shared/lib/motion'

ChartJS.register(LineElement, PointElement, LinearScale, CategoryScale, Filler, Tooltip)

export interface TrendSeries {
  label: string
  points: DailyTotal[]
  /** Design token of the line colour. */
  tone: 'chart-1' | 'chart-2'
}

/** All series are aligned by index on the first series' dates. */
const props = defineProps<{ series: TrendSeries[]; label: string }>()

const shortDate = (iso: string) => formatDate(iso).replace(/ \d{4}$/, '')

const DRAW_MS = 700
/** After the first draw, data updates tween between values instead of redrawing the line. */
let introDone = false

/**
 * Progressive line: on first draw each point appears in turn, left to right, growing out of the
 * previous one, so the line is drawn across the chart in 700 ms.
 */
function progressiveLine(count: number): ChartOptions<'line'>['animations'] {
  const step = DRAW_MS / Math.max(1, count)
  const intro = (ctx: ScriptableContext<'line'>) => !introDone && ctx.type === 'data'
  const shared = {
    type: 'number' as const,
    easing: (ctx: ScriptableContext<'line'>) => (intro(ctx) ? 'linear' : 'easeOutQuart'),
    duration: (ctx: ScriptableContext<'line'>) => (intro(ctx) ? step : DRAW_MS),
    delay: (ctx: ScriptableContext<'line'>) => (intro(ctx) ? ctx.dataIndex * step : 0),
  }
  const previousY = (ctx: ScriptableContext<'line'>) => {
    if (!intro(ctx)) return undefined
    if (ctx.dataIndex === 0) return ctx.chart.scales.y.getPixelForValue(0)
    const meta = ctx.chart.getDatasetMeta(ctx.datasetIndex)
    return meta.data[ctx.dataIndex - 1]?.getProps(['y'], true).y
  }
  return {
    x: { ...shared, from: (ctx: ScriptableContext<'line'>) => (intro(ctx) ? NaN : undefined) },
    y: { ...shared, from: previousY },
  } as unknown as ChartOptions<'line'>['animations']
}

const data = computed<ChartData<'line'>>(() => {
  const labels = props.series[0]?.points.map((p) => p.date) ?? []
  return {
    labels,
    datasets: props.series.map((s, i) => {
      const color = token(`color-${s.tone}`)
      const primary = i === 0
      return {
        label: s.label,
        data: s.points.map((p) => p.total),
        borderColor: color,
        borderWidth: primary ? 2.5 : 1.75,
        borderDash: primary ? [] : [5, 5],
        tension: 0.4,
        cubicInterpolationMode: 'monotone',
        pointRadius: 0,
        pointHoverRadius: 5,
        pointHoverBackgroundColor: color,
        pointHoverBorderColor: token('color-bg'),
        pointHoverBorderWidth: 2,
        fill: primary ? 'origin' : false,
        backgroundColor: (ctx: ScriptableContext<'line'>) => {
          const area = ctx.chart.chartArea
          if (!area) return withAlpha(color, 0.12)
          const g = ctx.chart.ctx.createLinearGradient(0, area.top, 0, area.bottom)
          g.addColorStop(0, withAlpha(color, 0.28))
          g.addColorStop(1, withAlpha(color, 0))
          return g
        },
        order: primary ? 0 : 1,
      }
    }),
  }
})

const options = computed<ChartOptions<'line'>>(() => {
  const subtle = token('color-fg-subtle')
  const font = { family: token('font-sans'), size: 11 }
  const labels = props.series[0]?.points.map((p) => p.date) ?? []
  return {
    responsive: true,
    maintainAspectRatio: false,
    animation: chartAnimation({
      onComplete: () => {
        introDone = true
      },
    }),
    ...(prefersReducedMotion() ? {} : { animations: progressiveLine(labels.length) }),
    interaction: { mode: 'index', intersect: false },
    layout: { padding: { top: 8 } },
    scales: {
      x: {
        grid: { display: false },
        border: { display: false },
        ticks: {
          color: subtle,
          font,
          maxRotation: 0,
          autoSkip: true,
          maxTicksLimit: 5,
          callback: (_v, i) => shortDate(labels[i] ?? ''),
        },
      },
      y: {
        beginAtZero: true,
        // An all-zero range would otherwise get 0…1 ticks.
        suggestedMax: 100_000,
        grid: { color: token('color-glass-border') },
        border: { display: false },
        ticks: {
          color: subtle,
          font,
          maxTicksLimit: 4,
          callback: (v) => compact(Number(v)),
        },
      },
    },
    plugins: {
      legend: { display: false },
      tooltip: {
        ...tooltipTheme(),
        callbacks: {
          title: (items) => formatDate(labels[items[0]?.dataIndex ?? 0] ?? ''),
          label: (item) => `${item.dataset.label}: ${formatRupiah(Number(item.raw))}`,
        },
      },
    },
  }
})

/** Axis ticks: `0`, `50rb`, `1,2jt`. */
function compact(n: number): string {
  if (n >= 1_000_000)
    return `${(n / 1_000_000).toLocaleString('id-ID', { maximumFractionDigits: 1 })}jt`
  if (n >= 1_000) return `${Math.round(n / 1_000)}rb`
  return String(n)
}
</script>

<template>
  <div class="relative h-full w-full" role="img" :aria-label="label">
    <Line :data="data" :options="options" />
  </div>
</template>
