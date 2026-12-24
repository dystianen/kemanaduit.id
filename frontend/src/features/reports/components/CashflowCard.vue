<script setup lang="ts">
import { ChartColumn } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { currentLocale } from '@/shared/i18n'
import { formatRupiah } from '@/shared/lib/format'
import { fromIsoDate, periodLabel } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useTrend } from '../api'
import { formatPercent } from '../lib/series'
import CashflowChart, { type CashflowPoint } from './CashflowChart.vue'

/** Income, expense and what was left over in the last six monthly periods. */
const props = defineProps<{
  gid: number | null | undefined
  /** `YYYY-MM-DD`: the last period shown is the one containing it. */
  to: string
}>()
const { t } = useI18n()

const trend = useTrend(
  () => props.gid,
  () => props.to,
)
const periods = computed(() => trend.data.value ?? [])

const points = computed<CashflowPoint[]>(() => {
  const lang = currentLocale()
  const fmt = new Intl.DateTimeFormat(lang === 'en' ? 'en-GB' : 'id-ID', { month: 'short' })
  return periods.value.map((p) => {
    // A period like 25 Nov – 24 Des is named after the month most of it falls in.
    const from = fromIsoDate(p.from)
    const named = from.getDate() > 15 ? fromIsoDate(p.to) : from
    return {
      tick: fmt.format(named),
      title: periodLabel('month', p, lang),
      income: p.income,
      expense: p.expense,
    }
  })
})

const income = computed(() => periods.value.reduce((s, p) => s + p.income, 0))
const expense = computed(() => periods.value.reduce((s, p) => s + p.expense, 0))
const empty = computed(() => income.value === 0 && expense.value === 0)
/** Months with any activity, so a new account isn't averaged over empty months. */
const activeMonths = computed(
  () => periods.value.filter((p) => p.income > 0 || p.expense > 0).length || 1,
)
const avg = (n: number) => formatRupiah(Math.round(n / activeMonths.value))
const savingsRate = computed(() =>
  income.value > 0 ? (income.value - expense.value) / income.value : null,
)
const ariaLabel = computed(() =>
  t('summary.cashflow.aria', {
    list: points.value
      .map((p) => `${p.title}: +${formatRupiah(p.income)} −${formatRupiah(p.expense)}`)
      .join('; '),
  }),
)
</script>

<template>
  <GlassCard as="section" aria-labelledby="cashflow-title" data-test="cashflow-card">
    <div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-2">
      <h2 id="cashflow-title" class="text-lg text-fg">{{ t('summary.cashflow.title') }}</h2>
      <ul class="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-fg-muted">
        <li class="inline-flex items-center gap-1.5">
          <span class="size-2.5 rounded-full bg-income" aria-hidden="true" />{{
            t('common.income')
          }}
        </li>
        <li class="inline-flex items-center gap-1.5">
          <span class="size-2.5 rounded-full bg-expense" aria-hidden="true" />{{
            t('common.expense')
          }}
        </li>
        <li class="inline-flex items-center gap-1.5">
          <span class="h-0.5 w-3 rounded-full bg-fg" aria-hidden="true" />{{
            t('summary.cashflow.net')
          }}
        </li>
      </ul>
    </div>
    <div class="h-[200px]">
      <Skeleton v-if="trend.isPending.value" rounded="inner" class="h-full" />
      <div
        v-else-if="trend.isError.value"
        class="grid h-full place-items-center content-center gap-3 text-center text-sm text-fg-muted"
      >
        <p>{{ t('common.chartFailed') }}</p>
        <AppButton variant="ghost" size="sm" @click="trend.refetch()">{{
          t('common.retry')
        }}</AppButton>
      </div>
      <div
        v-else-if="empty"
        class="flex h-full flex-col items-center justify-center gap-2 text-center text-sm text-fg-muted"
      >
        <ChartColumn :size="20" :stroke-width="1.75" aria-hidden="true" />
        <p>{{ t('summary.cashflow.empty') }}</p>
      </div>
      <CashflowChart v-else :points="points" :label="ariaLabel" />
    </div>
    <dl
      v-if="!trend.isPending.value && !empty"
      class="mt-4 grid grid-cols-2 gap-3 text-sm sm:grid-cols-4"
      data-test="cashflow-stats"
    >
      <div class="rounded-inner bg-glass px-3 py-2.5">
        <dt class="text-xs text-fg-subtle">{{ t('summary.cashflow.avgIncome') }}</dt>
        <dd class="font-semibold text-income tabular-nums">{{ avg(income) }}</dd>
      </div>
      <div class="rounded-inner bg-glass px-3 py-2.5">
        <dt class="text-xs text-fg-subtle">{{ t('summary.cashflow.avgExpense') }}</dt>
        <dd class="font-semibold text-expense tabular-nums">{{ avg(expense) }}</dd>
      </div>
      <div class="rounded-inner bg-glass px-3 py-2.5">
        <dt class="text-xs text-fg-subtle">{{ t('summary.cashflow.avgLeft') }}</dt>
        <dd
          :class="['font-semibold tabular-nums', income - expense < 0 ? 'text-expense' : 'text-fg']"
        >
          {{ avg(income - expense) }}
        </dd>
      </div>
      <div class="rounded-inner bg-glass px-3 py-2.5">
        <dt class="text-xs text-fg-subtle">{{ t('summary.cashflow.savingsRate') }}</dt>
        <dd
          :class="[
            'font-semibold tabular-nums',
            (savingsRate ?? 0) < 0 ? 'text-expense' : 'text-fg',
          ]"
        >
          {{
            savingsRate == null
              ? '–'
              : savingsRate < 0
                ? `−${formatPercent(-savingsRate)}`
                : formatPercent(savingsRate)
          }}
        </dd>
      </div>
    </dl>
  </GlassCard>
</template>
