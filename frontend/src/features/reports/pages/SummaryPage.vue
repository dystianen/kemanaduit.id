<script setup lang="ts">
import { ChartPie, CloudOff } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import { formatRupiah } from '@/shared/lib/format'
import { fromIsoDate, periodRange, todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import StatCard from '@/shared/ui/StatCard.vue'
import { useSummary } from '../api'
import { distinctColors } from '../components/chartTheme'
import CategoryBar from '../components/CategoryBar.vue'
import CategoryDonut from '../components/CategoryDonut.vue'
import PeriodPicker, { type PeriodValue } from '../components/PeriodPicker.vue'

const session = useSessionStore()
const gid = computed(() => session.activeGroup?.id)
const startDay = computed(() => session.me?.period_start_day ?? 1)
const today = computed(() => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta')))

const value = ref<PeriodValue>({ period: 'month', anchor: today.value })
const range = computed(() =>
  periodRange(value.value.period, fromIsoDate(value.value.anchor), startDay.value),
)

const summary = useSummary(gid, range)
const s = computed(() => summary.data.value)
const loading = computed(() => summary.isPending.value)
/** Single source for chart and legend colours (category colour, duplicates → palette tokens). */
const expenseColors = computed(() =>
  distinctColors((s.value?.expense_by_category ?? []).map((c) => c.color)),
)
const incomeColors = computed(() =>
  distinctColors((s.value?.income_by_category ?? []).map((c) => c.color)),
)
const money = (n: number | undefined) => formatRupiah(n ?? 0)
const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Periksa koneksi lalu coba lagi.'
</script>

<template>
  <div class="dash-grid">
    <GlassCard padding="sm" class="col-span-full">
      <PeriodPicker v-model="value" :start-day="startDay" :today="today" />
    </GlassCard>

    <EmptyState
      v-if="summary.isError.value"
      class="col-span-full"
      title="Gagal memuat summary"
      :description="errorMessage(summary.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="summary.isFetching.value" @click="summary.refetch()">
        Coba lagi
      </AppButton>
    </EmptyState>

    <template v-else>
      <div class="col-span-full grid grid-cols-2 gap-3 md:grid-cols-3 md:gap-5">
        <StatCard label="Pemasukan" :value="money(s?.income)" tone="income" :loading="loading" />
        <StatCard
          label="Pengeluaran"
          :value="money(s?.expense)"
          tone="expense"
          :loading="loading"
        />
        <div class="col-span-2 md:col-span-1">
          <StatCard
            label="Selisih"
            :value="money(s?.net)"
            :tone="(s?.net ?? 0) < 0 ? 'expense' : 'chart'"
            :loading="loading"
          />
        </div>
      </div>

      <GlassCard
        as="section"
        class="col-span-full lg:col-span-7"
        aria-labelledby="expense-cat-title"
      >
        <h2 id="expense-cat-title" class="mb-5 text-lg text-fg">Pengeluaran per Kategori</h2>
        <div v-if="loading" class="flex flex-col items-center gap-6 sm:flex-row">
          <Skeleton rounded="full" class="size-[220px] max-w-full shrink-0" />
          <div class="flex w-full flex-1 flex-col gap-3">
            <Skeleton v-for="i in 4" :key="i" class="h-6" />
          </div>
        </div>
        <EmptyState
          v-else-if="!s?.expense_by_category.length"
          class="border-0 bg-transparent shadow-none backdrop-blur-none"
          title="Belum ada data pengeluaran."
          description="Pengeluaran di periode ini akan muncul di sini."
          :icon="ChartPie"
        />
        <CategoryDonut
          v-else
          :items="s.expense_by_category"
          :colors="expenseColors"
          center-label="Pengeluaran"
        />
      </GlassCard>

      <GlassCard
        as="section"
        class="col-span-full lg:col-span-5"
        aria-labelledby="income-src-title"
      >
        <h2 id="income-src-title" class="mb-5 text-lg text-fg">Sumber Pemasukan</h2>
        <div v-if="loading" class="flex flex-col gap-3">
          <Skeleton v-for="i in 3" :key="i" class="h-8" />
        </div>
        <p
          v-else-if="!s?.income_by_category.length"
          class="rounded-inner bg-glass px-4 py-8 text-center text-sm text-fg-muted"
        >
          Belum ada pemasukan di periode ini.
        </p>
        <template v-else>
          <CategoryBar
            :items="s.income_by_category"
            :colors="incomeColors"
            :label="`Sumber pemasukan, total ${money(s.income)}`"
          />
          <ul class="mt-4 flex flex-col gap-1 border-t border-glass-border pt-4">
            <li
              v-for="(c, i) in s.income_by_category"
              :key="c.category_id ?? 'none'"
              class="flex min-w-0 items-center gap-3 px-2 py-1.5 text-sm"
            >
              <span
                class="size-2.5 shrink-0 rounded-full"
                :style="{ backgroundColor: incomeColors[i] }"
                aria-hidden="true"
              />
              <span class="shrink-0" aria-hidden="true">{{ c.icon }}</span>
              <span class="min-w-0 flex-1 truncate text-fg">{{ c.name }}</span>
              <span class="shrink-0 font-semibold text-fg tabular-nums">
                {{ money(c.total) }}
              </span>
            </li>
          </ul>
        </template>
      </GlassCard>
    </template>
  </div>
</template>
