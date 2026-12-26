<script setup lang="ts">
import { amountsHidden } from '@/shared/lib/privacy'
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
import { useI18n } from 'vue-i18n'
import { Line } from 'vue-chartjs'
import type { DailyTotal } from '@/shared/api/types'
import { currentLocale } from '@/shared/i18n'
import { token } from '@/shared/lib/color'
import { formatDate, formatRupiah } from '@/shared/lib/format'
import { prefersReducedMotion } from '@/shared/lib/motion'
import { compactRupiah, toCumulative } from '../lib/series'
import {
  chartAnimation,
  tooltipDot,
  tooltipTheme,
  trendColors,
  type TrendVariant,
} from './chartTheme'

ChartJS.register(LineElement, PointElement, LinearScale, CategoryScale, Filler, Tooltip)

/**
 * Cumulative spending of the current window (solid, filled) against the previous window
 * (dashed), aligned by day index on the current window's dates.
 */
const props = withDefaults(
  defineProps<{
    current: DailyTotal[]
    previous?: DailyTotal[] | null
    label: string
    /** `onAccent`: drawn on the solid lime card (dark ink line, dark grid and ticks). */
    variant?: TrendVariant
  }>(),
  { previous: null, variant: 'default' },
)

const colors = computed(() => trendColors(props.variant))
const { t } = useI18n()

const reduced = prefersReducedMotion()
/** First paint is revealed by the CSS clip-path; Chart.js only tweens later data updates. */
const mounted = ref(false)
onMounted(() => requestAnimationFrame(() => (mounted.value = true)))

const labels = computed(() => props.current.map((p) => p.date))
const cumCurrent = computed(() => toCumulative(props.current).map((p) => p.total))
const cumPrevious = computed(() =>
  props.previous ? toCumulative(props.previous).map((p) => p.total) : null,
)

const shortDate = (iso: string, lang = currentLocale()) =>
  formatDate(iso, lang).replace(/ \d{4}$/, '')

/** 1 px vertical line at the active x (this chart only). */
const crosshair: Plugin<'line'> = {
  id: 'kemanaduitCrosshair',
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
    ctx.strokeStyle = colors.value.crosshair
    ctx.stroke()
    ctx.restore()
  },
}
const plugins = [crosshair]

const data = computed<ChartData<'line'>>(() => {
  const c = colors.value
  const datasets: ChartData<'line'>['datasets'] = [
    {
      label: t('overview.chart.cumulative'),
      data: cumCurrent.value,
      borderColor: c.line,
      borderWidth: 2.5,
      tension: 0.35,
      cubicInterpolationMode: 'monotone',
      pointRadius: 0,
      pointHoverRadius: 4.5,
      pointHoverBackgroundColor: c.line,
      pointHoverBorderColor: c.pointRing,
      pointHoverBorderWidth: 2,
      fill: 'origin',
      backgroundColor: (ctx: ScriptableContext<'line'>) => {
        const area = ctx.chart.chartArea
        if (!area) return c.fillTop
        const g = ctx.chart.ctx.createLinearGradient(0, area.top, 0, area.bottom)
        g.addColorStop(0, c.fillTop)
        g.addColorStop(1, c.fillBottom)
        return g
      },
      order: 0,
    },
  ]
  if (cumPrevious.value)
    datasets.push({
      label: t('overview.chart.previous'),
      data: cumPrevious.value.slice(0, labels.value.length),
      borderColor: c.previous,
      backgroundColor: c.previous,
      borderWidth: 1.5,
      borderDash: [4, 4],
      tension: 0.35,
      cubicInterpolationMode: 'monotone',
      pointRadius: 0,
      pointHoverRadius: 3.5,
      pointHoverBackgroundColor: c.previous,
      pointHoverBorderColor: c.pointRing,
      pointHoverBorderWidth: 2,
      fill: false,
      order: 1,
    })
  return { labels: labels.value, datasets }
})

const options = computed<ChartOptions<'line'>>(() => {
  // Ticks and tooltips format amounts lazily: rebuild them when amounts are hidden or shown.
  void amountsHidden.value
  const c = colors.value
  const font = { family: token('font-sans'), size: 11 }
  const theme = tooltipTheme()
  // Read here so a language switch rebuilds the options (ticks and tooltips).
  const lang = currentLocale()
  const money = (n: number) => formatRupiah(n)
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
          color: c.ticks,
          font,
          maxRotation: 0,
          autoSkip: true,
          autoSkipPadding: 12,
          maxTicksLimit: 5,
          callback: (_v, i) => shortDate(labels.value[i] ?? '', lang),
        },
      },
      y: {
        min: 0,
        beginAtZero: true,
        // An all-zero range would otherwise get 0…1 ticks.
        suggestedMax: 100_000,
        grid: { color: c.grid, drawTicks: false },
        border: { display: false },
        ticks: {
          color: c.ticks,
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
        ...theme,
        callbacks: {
          title: (items) => formatDate(labels.value[items[0]?.dataIndex ?? 0] ?? '', lang),
          label: (item) => {
            const i = item.dataIndex
            if (item.datasetIndex === 0)
              return [
                t(
                  'overview.chart.cumulativeLine',
                  { amount: money(cumCurrent.value[i] ?? 0) },
                  { locale: lang },
                ),
                t(
                  'overview.chart.todayLine',
                  { amount: money(props.current[i]?.total ?? 0) },
                  { locale: lang },
                ),
              ]
            return t(
              'overview.chart.previousLine',
              { amount: money(cumPrevious.value?.[i] ?? 0) },
              { locale: lang },
            )
          },
          labelColor: (item) =>
            tooltipDot(item.datasetIndex === 0 ? c.dotCurrent : c.dotPrevious).labelColor(),
          labelPointStyle: tooltipDot(c.dotCurrent).labelPointStyle,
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
