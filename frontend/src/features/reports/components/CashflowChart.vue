<script setup lang="ts">
import { amountsHidden } from '@/shared/lib/privacy'
import {
  BarController,
  BarElement,
  CategoryScale,
  Chart as ChartJS,
  LinearScale,
  LineController,
  LineElement,
  PointElement,
  Tooltip,
  type ChartData,
  type ChartOptions,
} from 'chart.js'
import { computed } from 'vue'
import { Bar } from 'vue-chartjs'
import { useI18n } from 'vue-i18n'
import { currentLocale } from '@/shared/i18n'
import { canvasColor, token } from '@/shared/lib/color'
import { formatRupiah } from '@/shared/lib/format'
import { compactRupiah } from '../lib/series'
import { chartAnimation, faintGrid, tooltipTheme } from './chartTheme'

ChartJS.register(
  BarController,
  BarElement,
  LineController,
  LineElement,
  PointElement,
  LinearScale,
  CategoryScale,
  Tooltip,
)

export interface CashflowPoint {
  /** Axis label (`Des`). */
  tick: string
  /** Tooltip title (`Desember 2026`). */
  title: string
  income: number
  expense: number
}

const props = defineProps<{ points: CashflowPoint[]; label: string }>()
const { t } = useI18n()

const colors = () => ({
  income: canvasColor(token('color-income')),
  expense: canvasColor(token('color-expense')),
  net: canvasColor(token('color-fg')),
})

const data = computed<ChartData<'bar' | 'line'>>(() => {
  const c = colors()
  return {
    labels: props.points.map((p) => p.tick),
    datasets: [
      {
        type: 'line' as const,
        label: t('summary.cashflow.net'),
        data: props.points.map((p) => p.income - p.expense),
        borderColor: c.net,
        backgroundColor: c.net,
        borderWidth: 2,
        pointRadius: 3,
        pointHoverRadius: 5,
        tension: 0.3,
        order: 0,
      },
      {
        type: 'bar' as const,
        label: t('common.income'),
        data: props.points.map((p) => p.income),
        backgroundColor: c.income,
        borderRadius: 6,
        borderSkipped: false,
        barPercentage: 0.75,
        categoryPercentage: 0.7,
        order: 1,
      },
      {
        type: 'bar' as const,
        label: t('common.expense'),
        data: props.points.map((p) => p.expense),
        backgroundColor: c.expense,
        borderRadius: 6,
        borderSkipped: false,
        barPercentage: 0.75,
        categoryPercentage: 0.7,
        order: 1,
      },
    ],
  }
})

const options = computed<ChartOptions<'bar' | 'line'>>(() => {
  // Ticks and tooltips format amounts lazily: rebuild them when amounts are hidden or shown.
  void amountsHidden.value
  const subtle = canvasColor(token('color-fg-subtle'))
  const font = { family: token('font-sans'), size: 11 }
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
        ticks: { color: subtle, font, maxRotation: 0 },
      },
      y: {
        grid: { color: faintGrid(), drawTicks: false },
        border: { display: false },
        suggestedMax: 100_000,
        ticks: {
          color: subtle,
          font,
          padding: 8,
          maxTicksLimit: 4,
          callback: (v) => compactRupiah(Number(v), lang),
        },
      },
    },
    plugins: {
      legend: { display: false },
      tooltip: {
        ...tooltipTheme(),
        callbacks: {
          title: (items) => props.points[items[0]?.dataIndex ?? 0]?.title ?? '',
          label: (item) => `${item.dataset.label}: ${formatRupiah(Number(item.raw))}`,
        },
      },
    },
  }
})
</script>

<template>
  <div class="relative h-full w-full" role="img" :aria-label="label">
    <Bar :data="data as ChartData<'bar'>" :options="options as ChartOptions<'bar'>" />
  </div>
</template>
