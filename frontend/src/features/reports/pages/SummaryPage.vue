<script setup lang="ts">
import { ChartColumn, ChartPie, CloudOff } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import { currentLocale } from '@/shared/i18n'
import { formatDate, formatRupiah } from '@/shared/lib/format'
import { fromIsoDate, periodRange, todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import StatCard from '@/shared/ui/StatCard.vue'
import { useDaily, useSummary } from '../api'
import { distinctColors } from '@/shared/lib/color'
import BudgetCard from '../components/BudgetCard.vue'
import CashflowCard from '../components/CashflowCard.vue'
import CategoryBreakdown from '../components/CategoryBreakdown.vue'
import CommitmentsCard from '../components/CommitmentsCard.vue'
import GoalsProgressCard from '../components/GoalsProgressCard.vue'
import NetWorthCard from '../components/NetWorthCard.vue'
import DailyBars, { type BarPoint } from '../components/DailyBars.vue'
import InsightsCard from '../components/InsightsCard.vue'
import PeriodPicker, { type PeriodValue } from '../components/PeriodPicker.vue'
import { toMonthly } from '../lib/series'

const session = useSessionStore()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)
const startDay = computed(() => session.me?.period_start_day ?? 1)
const today = computed(() => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta')))

const value = ref<PeriodValue>({ period: 'month', anchor: today.value })
const range = computed(() =>
  periodRange(value.value.period, fromIsoDate(value.value.anchor), startDay.value),
)

const summary = useSummary(gid, range)
/** Insights up to today (a period in progress is compared with the same days before). */
const insightRange = computed(() => ({
  from: range.value.from,
  to:
    range.value.to > today.value && range.value.from <= today.value ? today.value : range.value.to,
}))
const showInsights = computed(() => value.value.period !== 'day')
const s = computed(() => summary.data.value)
const loading = computed(() => summary.isPending.value)
/** Single source for chart and legend colours (category colour, duplicates → palette tokens). */
const expenseColors = computed(() =>
  distinctColors((s.value?.expense_by_category ?? []).map((c) => c.color)),
)
const incomeColors = computed(() =>
  distinctColors((s.value?.income_by_category ?? []).map((c) => c.color)),
)

/** Daily spending bars: one per day (per month for "Tahun"); hidden for "Hari". */
const showDaily = computed(() => value.value.period !== 'day')
const daily = useDaily(gid, () => ({ kind: 'expense' as const, ...range.value }), showDaily)
const isYear = computed(() => value.value.period === 'year')
const barPoints = computed<BarPoint[]>(() => {
  const points = daily.data.value ?? []
  const lang = currentLocale()
  if (isYear.value)
    return toMonthly(points, lang).map((m) => ({
      tick: m.label,
      title: `${m.label} ${m.month.slice(0, 4)}`,
      total: m.total,
    }))
  return points.map((p) => ({
    tick: formatDate(p.date, lang).replace(/ \d{4}$/, ''),
    title: formatDate(p.date, lang),
    total: p.total,
  }))
})
const dailyTotal = computed(() => barPoints.value.reduce((sum, p) => sum + p.total, 0))

const money = (n: number | undefined) => formatRupiah(n ?? 0)
const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : t('errors.checkConnection')
</script>

<template>
  <div class="stagger dash-grid">
    <GlassCard padding="sm" class="col-span-full">
      <PeriodPicker v-model="value" :start-day="startDay" :today="today" />
    </GlassCard>

    <EmptyState
      v-if="summary.isError.value"
      class="col-span-full"
      :title="t('summary.loadFailed')"
      :description="errorMessage(summary.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="summary.isFetching.value" @click="summary.refetch()">
        {{ t('common.retry') }}
      </AppButton>
    </EmptyState>

    <template v-else>
      <div class="col-span-full grid grid-cols-2 gap-3 md:grid-cols-3 md:gap-5">
        <StatCard
          :label="t('common.income')"
          :amount="s?.income ?? 0"
          strip="income"
          :loading="loading"
        />
        <StatCard
          :label="t('common.expense')"
          :amount="s?.expense ?? 0"
          strip="expense"
          :loading="loading"
        />
        <div class="col-span-2 md:col-span-1">
          <StatCard
            :label="t('common.net')"
            :amount="s?.net ?? 0"
            :strip="(s?.net ?? 0) < 0 ? 'expense' : 'chart'"
            :loading="loading"
          />
        </div>
      </div>

      <InsightsCard v-if="showInsights" class="col-span-full" :gid="gid" :range="insightRange" />

      <CashflowCard class="col-span-full" :gid="gid" :to="range.to" />

      <GlassCard v-if="showDaily" as="section" class="col-span-full" aria-labelledby="daily-title">
        <div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
          <h2 id="daily-title" class="text-lg text-fg">
            {{ isYear ? t('summary.monthlyTitle') : t('summary.dailyTitle') }}
          </h2>
          <p v-if="!daily.isPending.value" class="text-sm text-fg-muted">
            {{ t('common.total') }}
            <span class="font-display font-semibold text-fg tabular-nums">{{
              money(dailyTotal)
            }}</span>
          </p>
        </div>
        <div class="h-[140px]">
          <Skeleton v-if="daily.isPending.value" rounded="inner" class="h-full" />
          <div
            v-else-if="daily.isError.value"
            class="grid h-full place-items-center content-center gap-3 text-center text-sm text-fg-muted"
          >
            <p>{{ t('common.chartFailed') }}</p>
            <AppButton variant="ghost" size="sm" @click="daily.refetch()">{{
              t('common.retry')
            }}</AppButton>
          </div>
          <div
            v-else-if="dailyTotal === 0"
            class="flex h-full flex-col items-center justify-center gap-2 text-center text-sm text-fg-muted"
          >
            <ChartColumn :size="20" :stroke-width="1.75" aria-hidden="true" />
            <p>{{ t('summary.noExpensePeriod') }}</p>
          </div>
          <DailyBars
            v-else
            :points="barPoints"
            :label="
              t(isYear ? 'summary.monthlyAria' : 'summary.dailyAria', { total: money(dailyTotal) })
            "
          />
        </div>
      </GlassCard>

      <GlassCard
        as="section"
        class="col-span-full lg:col-span-7"
        aria-labelledby="expense-cat-title"
      >
        <div class="mb-5 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
          <h2 id="expense-cat-title" class="text-lg text-fg">
            {{ t('summary.expenseByCategory') }}
          </h2>
          <p v-if="!loading" class="text-sm text-fg-muted">
            {{ t('common.total') }}
            <span class="font-display font-semibold text-fg tabular-nums">{{
              money(s?.expense)
            }}</span>
          </p>
        </div>
        <div v-if="loading" class="flex flex-col gap-4">
          <Skeleton class="h-3" />
          <Skeleton v-for="i in 4" :key="i" rounded="inner" class="h-12" />
        </div>
        <EmptyState
          v-else-if="!s?.expense_by_category.length"
          class="border-0 bg-transparent shadow-none backdrop-blur-none"
          :title="t('summary.noExpenseData')"
          :description="t('summary.noExpenseDataDesc')"
          :icon="ChartPie"
        />
        <CategoryBreakdown
          v-else
          :items="s.expense_by_category"
          :colors="expenseColors"
          show-allocation
          tone="expense"
          :range="range"
        />
      </GlassCard>

      <GlassCard
        as="section"
        class="col-span-full lg:col-span-5"
        aria-labelledby="income-src-title"
      >
        <div class="mb-5 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
          <h2 id="income-src-title" class="text-lg text-fg">{{ t('summary.incomeSources') }}</h2>
          <p v-if="!loading" class="text-sm text-fg-muted">
            {{ t('common.total') }}
            <span class="font-display font-semibold text-fg tabular-nums">{{
              money(s?.income)
            }}</span>
          </p>
        </div>
        <div v-if="loading" class="flex flex-col gap-3">
          <Skeleton v-for="i in 3" :key="i" rounded="inner" class="h-12" />
        </div>
        <p
          v-else-if="!s?.income_by_category.length"
          class="rounded-inner bg-glass px-4 py-8 text-center text-sm text-fg-muted"
        >
          {{ t('summary.noIncome') }}
        </p>
        <CategoryBreakdown
          v-else
          :items="s.income_by_category"
          :colors="incomeColors"
          :show-allocation="false"
          tone="income"
          :range="range"
        />
      </GlassCard>

      <div class="col-span-full mt-2">
        <h2 class="text-xl text-fg">{{ t('summary.picture.title') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('summary.picture.desc') }}</p>
      </div>
      <NetWorthCard class="col-span-full lg:col-span-6" :gid="gid" />
      <CommitmentsCard class="col-span-full lg:col-span-6" :gid="gid" :to="range.to" />
      <GoalsProgressCard class="col-span-full lg:col-span-6" :gid="gid" />
      <BudgetCard class="col-span-full lg:col-span-6" :gid="gid" :range="range" />
    </template>
  </div>
</template>
