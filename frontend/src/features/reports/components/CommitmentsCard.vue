<script setup lang="ts">
import { ArrowRight, ReceiptText } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useRecurring } from '@/features/recurring/api'
import { lastPaymentOn, monthlyAmount, paymentsLeft } from '@/features/recurring/lib'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate } from '@/shared/lib/period'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useTrend } from '../api'
import { formatPercent } from '../lib/series'

/** Fixed monthly costs (bills, subscriptions, installments) against the average income. */
const props = defineProps<{
  gid: number | null | undefined
  /** `YYYY-MM-DD`: the income average covers the six periods up to it. */
  to: string
}>()
const { t } = useI18n()
const list = useRecurring(() => props.gid)
const trend = useTrend(
  () => props.gid,
  () => props.to,
)

const items = computed(() => list.data.value ?? [])
const monthly = computed(() => monthlyAmount(items.value, 'expense'))
const avgIncome = computed(() => {
  const active = (trend.data.value ?? []).filter((p) => p.income > 0)
  return active.length ? active.reduce((s, p) => s + p.income, 0) / active.length : 0
})
/** Share of the average income already spoken for (null without income). */
const share = computed(() => (avgIncome.value > 0 ? monthly.value / avgIncome.value : null))
const plans = computed(() =>
  items.value
    .filter((r) => r.active && r.kind === 'expense' && r.installments != null)
    .map((r) => {
      const left = paymentsLeft(r) ?? 0
      return {
        r,
        ratio: r.installments ? Math.min(1, r.installments_paid / r.installments) : 0,
        leftAmount: left * r.amount,
        last: lastPaymentOn(r),
      }
    })
    .sort((a, b) => (a.last ?? '').localeCompare(b.last ?? '')),
)
const leftTotal = computed(() => plans.value.reduce((s, p) => s + p.leftAmount, 0))
</script>

<template>
  <GlassCard as="section" aria-labelledby="commit-title" data-test="commitments-card">
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <h2 id="commit-title" class="text-lg text-fg">{{ t('summary.commit.title') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('summary.commit.desc') }}</p>
      </div>
      <RouterLink
        :to="{ name: 'recurring' }"
        class="grid size-11 shrink-0 place-items-center rounded-control bg-fg text-on-accent transition-[filter,scale] hover:brightness-95 active:scale-[0.97]"
        :aria-label="t('bills.manage')"
      >
        <ArrowRight :size="18" :stroke-width="1.75" />
      </RouterLink>
    </div>

    <div v-if="list.isPending.value" class="mt-4 flex flex-col gap-3">
      <Skeleton class="h-10 w-40" />
      <Skeleton rounded="inner" class="h-14" />
    </div>
    <div
      v-else-if="monthly === 0 && !plans.length"
      class="mt-4 flex items-center gap-3 rounded-inner bg-glass px-4 py-4 text-sm text-fg-muted"
    >
      <ReceiptText :size="20" :stroke-width="1.75" class="shrink-0" aria-hidden="true" />
      <p class="min-w-0 flex-1">{{ t('bills.empty') }}</p>
      <RouterLink
        :to="{ name: 'recurring' }"
        class="shrink-0 font-semibold text-accent hover:underline"
        >{{ t('bills.add') }}</RouterLink
      >
    </div>
    <template v-else>
      <p
        class="mt-3 font-display text-[28px] leading-tight font-semibold text-fg tabular-nums"
        data-test="commit-monthly"
      >
        {{ formatRupiah(monthly)
        }}<span class="text-base font-medium text-fg-muted">{{
          t('summary.commit.perMonth')
        }}</span>
      </p>
      <template v-if="share != null">
        <div
          class="mt-3 h-2 overflow-hidden rounded-full bg-glass-strong"
          role="progressbar"
          :aria-valuenow="Math.round(Math.min(1, share) * 100)"
          aria-valuemin="0"
          aria-valuemax="100"
          :aria-label="t('summary.commit.shareAria')"
        >
          <div
            :class="[
              'h-full rounded-full',
              share > 0.5 ? 'bg-expense' : share > 0.3 ? 'bg-warn' : 'bg-accent',
            ]"
            :style="{ width: `${Math.min(1, share) * 100}%` }"
          />
        </div>
        <p class="mt-1.5 text-xs text-fg-muted" data-test="commit-share">
          {{
            t('summary.commit.share', {
              pct: formatPercent(share),
              income: formatRupiah(Math.round(avgIncome)),
            })
          }}
        </p>
      </template>

      <template v-if="plans.length">
        <h3 class="mt-5 text-sm font-semibold text-fg">
          {{ t('summary.commit.plans', { left: formatRupiah(leftTotal) }) }}
        </h3>
        <ul class="mt-3 flex flex-col gap-3">
          <li v-for="p in plans" :key="p.r.id" data-test="commit-plan">
            <div class="flex min-w-0 items-baseline gap-2 text-sm">
              <span class="min-w-0 flex-1 truncate text-fg">{{ p.r.note }}</span>
              <span class="shrink-0 text-xs text-fg-muted tabular-nums"
                >{{ p.r.installments_paid }}/{{ p.r.installments }}</span
              >
            </div>
            <div
              class="mt-1.5 h-1.5 overflow-hidden rounded-full bg-glass-strong"
              aria-hidden="true"
            >
              <div class="h-full rounded-full bg-accent" :style="{ width: `${p.ratio * 100}%` }" />
            </div>
            <p class="mt-1 text-xs text-fg-subtle tabular-nums">
              {{ t('summary.commit.left', { amount: formatRupiah(p.leftAmount) }) }}
              <template v-if="p.last">
                · {{ t('summary.commit.until', { date: formatShortDate(p.last) }) }}</template
              >
            </p>
          </li>
        </ul>
      </template>
    </template>
  </GlassCard>
</template>
