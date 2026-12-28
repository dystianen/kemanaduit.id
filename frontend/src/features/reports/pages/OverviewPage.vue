<script setup lang="ts">
import { ArrowRight, CloudOff, MessageSquarePlus, Plus, Send } from 'lucide-vue-next'
import { computed } from 'vue'
import { I18nT, useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useAppConfig } from '@/features/auth/api'
import ChallengeCard from '@/features/progress/components/ChallengeCard.vue'
import SetupChecklistCard from '@/features/onboarding/components/SetupChecklistCard.vue'
import { useSetupChecklist } from '@/features/onboarding/lib/useSetupChecklist'
import ProgressCard from '@/features/progress/components/ProgressCard.vue'
import BillsCard from '@/features/recurring/components/BillsCard.vue'
import { useSessionStore } from '@/features/auth/store'
import TxList from '@/features/transactions/components/TxList.vue'
import QuickEntryBar from '@/features/transactions/components/QuickEntryBar.vue'
import { useTxComposer } from '@/features/transactions/composer'
import { walletIcons, walletKindKey } from '@/features/wallets/kinds'
import { telegramUrl } from '@/layouts/nav'
import { ApiError } from '@/shared/api/client'
import { formatRupiah } from '@/shared/lib/format'
import { addDays, periodLabel, periodRange, todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import StatCard from '@/shared/ui/StatCard.vue'
import { useDaily, useOverview } from '../api'
import AffordCard from '../components/AffordCard.vue'
import BudgetCard from '../components/BudgetCard.vue'
import ConnectTelegramCard from '../components/ConnectTelegramCard.vue'
import InstallHint from '../components/InstallHint.vue'
import TrendChart from '../components/TrendChart.vue'

const session = useSessionStore()
const config = useAppConfig()
const composer = useTxComposer()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)
// The setup checklist already lists Telegram: show one or the other.
const checklist = useSetupChecklist()

const today = computed(() => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta')))
const month = computed(() =>
  periodRange(
    'month',
    todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'),
    session.me?.period_start_day ?? 1,
  ),
)
const monthLabel = computed(() => periodLabel('month', month.value))
const heroTitle = computed(() =>
  (session.me?.period_start_day ?? 1) === 1
    ? t('overview.netThisMonth')
    : t('overview.netThisPeriod'),
)

const overview = useOverview(gid, month)
const last30 = useDaily(gid, () => ({
  kind: 'expense' as const,
  from: addDays(today.value, -29),
  to: today.value,
}))
const prev30 = useDaily(gid, () => ({
  kind: 'expense' as const,
  from: addDays(today.value, -59),
  to: addDays(today.value, -30),
}))

const firstName = computed(
  () => (session.me?.display_name ?? '').trim().split(/\s+/)[0] || t('overview.you'),
)
const botUrl = computed(() =>
  config.data.value?.bot_username ? telegramUrl(config.data.value.bot_username) : null,
)

const o = computed(() => overview.data.value)
const loading = computed(() => overview.isPending.value)
const net = computed(() => o.value?.net ?? 0)
const money = (n: number | undefined) => formatRupiah(n ?? 0)
const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : t('errors.checkConnection')

const total30 = computed(() => (last30.data.value ?? []).reduce((s, d) => s + d.total, 0))
const totalPrev30 = computed(() => (prev30.data.value ?? []).reduce((s, d) => s + d.total, 0))
/** Nothing spent in either window: show a quiet message instead of a flat chart. */
const trendEmpty = computed(() => total30.value === 0 && totalPrev30.value === 0)
const trendDelta = computed(() => {
  if (!prev30.data.value || totalPrev30.value === 0) return null
  const pct = Math.round(((total30.value - totalPrev30.value) / totalPrev30.value) * 100)
  return { pct, up: pct > 0 }
})
</script>

<template>
  <EmptyState
    v-if="overview.isError.value"
    :title="t('overview.loadFailed')"
    :description="errorMessage(overview.error.value)"
    :icon="CloudOff"
  >
    <AppButton :loading="overview.isFetching.value" @click="overview.refetch()">{{
      t('common.retry')
    }}</AppButton>
  </EmptyState>

  <div v-else class="grid grid-cols-1 gap-5 md:grid-cols-6 lg:grid-cols-12">
    <!-- Mobile install nudge (only while the browser offers install); sits above the hero. -->
    <InstallHint />
    <!-- New accounts: what is still to set up (Telegram included). -->
    <SetupChecklistCard />
    <!-- Accounts without Telegram (e.g. new from Google): connect the bot to this account. -->
    <ConnectTelegramCard v-if="!checklist.visible.value" />
    <!-- Left column (lg): hero, bills + budget, recent, afford. Below lg the wrappers dissolve so cards can be reordered. -->
    <div class="contents lg:col-span-8 lg:flex lg:flex-col lg:gap-5">
      <GlassCard
        as="section"
        padding="none"
        strong
        class="reveal relative order-1 overflow-hidden p-5 md:col-span-6 md:p-8 lg:order-none"
        :style="{ '--i': 0 }"
        aria-labelledby="hero-title"
      >
        <div class="relative flex flex-col gap-6">
          <div class="flex flex-wrap items-start justify-between gap-x-6 gap-y-5">
            <div class="min-w-0">
              <I18nT
                id="hero-title"
                keypath="overview.hello"
                tag="p"
                class="text-[15px] text-fg-muted"
              >
                <template #name>
                  <span class="font-semibold text-fg">{{ firstName }}</span>
                </template>
              </I18nT>
              <p class="mt-4 text-sm text-fg-muted">{{ heroTitle }} · {{ monthLabel }}</p>
              <Skeleton v-if="loading" class="mt-2 h-14 w-64 max-w-full" />
              <div v-else class="mt-1 flex flex-wrap items-center gap-x-3 gap-y-2">
                <p
                  data-test="hero-net"
                  class="font-display text-[clamp(2.5rem,1.6rem+3.6vw,4rem)] leading-none font-semibold tracking-tight text-fg tabular-nums [overflow-wrap:anywhere]"
                >
                  <AnimatedAmount :value="net" />
                </p>
                <span
                  data-test="hero-net-sign"
                  :class="[
                    'inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-xs font-semibold',
                    net >= 0 ? 'bg-income/15 text-income' : 'bg-expense/15 text-expense',
                  ]"
                >
                  <span aria-hidden="true">{{ net >= 0 ? '▲' : '▼' }}</span>
                  {{ net >= 0 ? t('overview.surplus') : t('overview.deficit') }}
                </span>
              </div>
            </div>
            <AppButton v-if="botUrl" :href="botUrl" variant="primary" size="lg">
              <Send :size="18" :stroke-width="1.75" aria-hidden="true" />
              {{ t('nav.recordViaTelegram') }}
            </AppButton>
            <AppButton
              v-else
              variant="primary"
              size="lg"
              aria-haspopup="dialog"
              @click="composer.openNew()"
            >
              <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
              {{ t('overview.recordTx') }}
            </AppButton>
          </div>
          <div class="@container">
            <div
              class="grid grid-cols-2 gap-2 rounded-card border border-glass-border bg-glass p-1.5 md:p-2 @[46rem]:grid-cols-4"
            >
              <StatCard
                :label="t('common.income')"
                :amount="o?.income ?? 0"
                tone="cyan"
                :loading="loading"
              />
              <StatCard
                :label="t('common.expense')"
                :amount="o?.expense ?? 0"
                strip="expense"
                :loading="loading"
              />
              <StatCard
                :label="t('common.net')"
                :amount="o?.net ?? 0"
                :strip="(o?.net ?? 0) < 0 ? 'expense' : 'income'"
                :loading="loading"
              />
              <StatCard
                :label="t('common.totalBalance')"
                :amount="o?.total_balance ?? 0"
                strip="neutral"
                :loading="loading"
              />
            </div>
          </div>
          <QuickEntryBar />
        </div>
      </GlassCard>

      <!-- lg: bills and budget side by side under the hero. -->
      <div class="contents lg:grid lg:grid-cols-2 lg:items-start lg:gap-5">
        <BillsCard
          :gid="gid"
          :range="month"
          :today="today"
          hide-empty-on-mobile
          class="reveal order-4 md:col-span-6 lg:order-none lg:col-span-1"
          :style="{ '--i': 3 }"
        />
        <BudgetCard
          :gid="gid"
          :range="month"
          hide-empty-on-mobile
          class="reveal order-6 md:col-span-6 lg:order-none lg:col-span-1"
          :style="{ '--i': 4 }"
        />
      </div>

      <EmptyState
        v-if="!loading && o && o.recent.length === 0"
        class="reveal order-5 md:col-span-6 lg:order-none"
        :style="{ '--i': 3 }"
        :title="t('overview.emptyTitle')"
        :description="t('overview.emptyDesc')"
        :icon="MessageSquarePlus"
      >
        <AppButton v-if="botUrl" :href="botUrl" variant="accent">
          <Send :size="18" :stroke-width="1.75" aria-hidden="true" />
          {{ t('overview.openBot') }}
        </AppButton>
      </EmptyState>
      <GlassCard
        v-else
        as="section"
        class="reveal order-5 flex flex-col md:col-span-6 lg:order-none"
        :style="{ '--i': 3 }"
        aria-labelledby="recent-title"
      >
        <h2 id="recent-title" class="mb-4 text-lg text-fg">{{ t('overview.recent') }}</h2>
        <div v-if="loading" class="flex flex-col gap-2">
          <Skeleton v-for="i in 4" :key="i" rounded="inner" class="h-[70px]" />
        </div>
        <TxList v-else :items="o?.recent ?? []" compact />
        <RouterLink
          v-if="!loading && (o?.recent.length ?? 0) > 0"
          :to="{ name: 'transactions' }"
          class="mt-3 inline-flex h-11 items-center justify-center gap-1.5 rounded-full border border-glass-border text-sm font-semibold text-fg transition-colors hover:bg-glass-strong"
        >
          {{ t('overview.seeAllTx') }}
          <ArrowRight :size="16" :stroke-width="1.75" aria-hidden="true" />
        </RouterLink>
      </GlassCard>

      <AffordCard
        :gid="gid"
        class="reveal order-8 md:col-span-6 lg:order-none"
        :style="{ '--i': 5 }"
      />
    </div>

    <!-- Right column (lg): progress, challenge, trend, wallets. On phones the trend and
         wallets are hidden: the hero already shows the total balance and Summary has the charts. -->
    <div class="contents lg:col-span-4 lg:flex lg:flex-col lg:gap-5">
      <ProgressCard
        class="reveal order-2 md:col-span-3 lg:order-none"
        :style="{ '--i': 1 }"
        :gid="gid"
        :shared="session.activeGroup ? !session.activeGroup.is_personal : false"
        :user-id="session.me?.id"
      />
      <ChallengeCard
        class="reveal order-3 md:col-span-3 lg:order-none"
        :style="{ '--i': 1 }"
        :today="today"
        :gid="gid"
        :user-id="session.me?.id"
        :group-name="
          session.activeGroup && !session.activeGroup.is_personal ? session.activeGroup.name : null
        "
      />
      <!-- Signature highlight: a solid lime card with dark ink text and a dark line chart. -->
      <section
        data-test="trend-card"
        class="reveal order-7 flex flex-col rounded-card bg-accent p-5 text-on-accent max-md:hidden md:col-span-3 md:p-6 lg:order-none"
        :style="{ '--i': 1 }"
        aria-labelledby="trend-title"
      >
        <div class="flex items-start justify-between gap-3">
          <div class="min-w-0">
            <h2 id="trend-title" class="text-lg">{{ t('overview.trendTitle') }}</h2>
            <Skeleton v-if="last30.isPending.value" on-accent class="mt-2 h-7 w-32" />
            <p v-else class="mt-1 font-display text-2xl font-semibold tabular-nums">
              {{ money(total30) }}
            </p>
          </div>
          <span
            v-if="trendDelta"
            class="mt-1 shrink-0 rounded-full bg-on-accent px-2.5 py-1 text-xs font-semibold text-accent tabular-nums"
            :aria-label="
              t(trendDelta.up ? 'overview.trendUp' : 'overview.trendDown', {
                pct: Math.abs(trendDelta.pct),
              })
            "
          >
            {{ trendDelta.up ? '+' : '' }}{{ trendDelta.pct }}%
          </span>
        </div>
        <div
          v-if="!trendEmpty"
          class="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-xs font-medium text-on-accent/75"
        >
          <span class="inline-flex items-center gap-1.5">
            <span class="h-0.5 w-4 rounded-full bg-on-accent" aria-hidden="true" />{{
              t('overview.last30')
            }}
          </span>
          <span class="inline-flex items-center gap-1.5">
            <span
              class="h-0 w-4 border-t-2 border-dashed border-on-accent/35"
              aria-hidden="true"
            />{{ t('overview.prev30') }}
          </span>
        </div>
        <div class="mt-4 h-48 lg:h-64">
          <Skeleton v-if="last30.isPending.value" on-accent rounded="inner" class="h-full" />
          <div
            v-else-if="last30.isError.value"
            class="grid h-full place-items-center content-center gap-3 text-center text-sm text-on-accent/75"
          >
            <p>{{ t('common.chartFailed') }}</p>
            <AppButton variant="ink" size="sm" @click="last30.refetch()">{{
              t('common.retry')
            }}</AppButton>
          </div>
          <p
            v-else-if="trendEmpty"
            class="grid h-full place-items-center px-4 text-center text-sm text-on-accent/75"
          >
            {{ t('overview.trendEmpty') }}
          </p>
          <TrendChart
            v-else
            variant="onAccent"
            :current="last30.data.value ?? []"
            :previous="prev30.data.value"
            :label="
              prev30.data.value
                ? t('overview.trendAriaPrev', {
                    total: money(total30),
                    previous: money(totalPrev30),
                  })
                : t('overview.trendAria', { total: money(total30) })
            "
          />
        </div>
      </section>

      <GlassCard
        as="section"
        class="reveal order-7 max-md:hidden md:col-span-3 lg:order-none"
        :style="{ '--i': 2 }"
        aria-labelledby="wallets-title"
      >
        <div class="flex items-start justify-between gap-3">
          <div class="min-w-0">
            <h2 id="wallets-title" class="text-lg text-fg">{{ t('overview.walletsTitle') }}</h2>
            <p class="mt-1 text-sm text-fg-muted">{{ t('common.totalBalance') }}</p>
            <Skeleton v-if="loading" class="mt-1 h-8 w-40" />
            <p
              v-else
              :class="[
                'font-display text-[28px] leading-tight font-semibold tabular-nums',
                (o?.total_balance ?? 0) < 0 ? 'text-expense' : 'text-fg',
              ]"
            >
              <AnimatedAmount :value="o?.total_balance ?? 0" />
            </p>
          </div>
          <RouterLink
            :to="{ name: 'wallets' }"
            class="grid size-11 shrink-0 place-items-center rounded-control bg-fg text-on-accent transition-[filter,scale] hover:brightness-95 active:scale-[0.97]"
            :aria-label="t('overview.manageWallets')"
          >
            <ArrowRight :size="18" :stroke-width="1.75" />
          </RouterLink>
        </div>
        <div v-if="loading" class="mt-4 flex flex-col gap-2">
          <Skeleton v-for="i in 3" :key="i" rounded="inner" class="h-14" />
        </div>
        <ul v-else class="mt-4 flex flex-col gap-2">
          <li
            v-for="w in o?.wallets ?? []"
            :key="w.id"
            class="flex min-w-0 items-center gap-3 rounded-inner bg-glass px-3 py-2.5"
          >
            <span
              class="grid size-10 shrink-0 place-items-center rounded-control bg-glass-strong text-fg-muted"
              aria-hidden="true"
            >
              <component :is="walletIcons[w.kind]" :size="18" :stroke-width="1.75" />
            </span>
            <div class="min-w-0 flex-1">
              <p class="truncate text-sm font-semibold text-fg">{{ w.name }}</p>
              <p class="text-xs text-fg-subtle">{{ t(walletKindKey(w.kind)) }}</p>
            </div>
            <span
              :class="[
                'shrink-0 text-sm font-semibold tabular-nums',
                w.balance < 0 ? 'text-expense' : 'text-fg',
              ]"
            >
              {{ money(w.balance) }}
            </span>
          </li>
        </ul>
      </GlassCard>
    </div>
  </div>
</template>
