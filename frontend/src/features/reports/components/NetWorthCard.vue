<script setup lang="ts">
import { ArrowRight } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useDebts } from '@/features/debts/api'
import { useGoals } from '@/features/goals/api'
import { useWallets } from '@/features/wallets/api'
import { distinctColors, token } from '@/shared/lib/color'
import { formatRupiah } from '@/shared/lib/format'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { netWorth } from '../lib/picture'
import { allocationSegments, formatPercent } from '../lib/series'

/** Where the money is now: wallets, receivables and separate goal savings, minus debts. */
const props = defineProps<{ gid: number | null | undefined }>()
const { t } = useI18n()
const gid = () => props.gid

const wallets = useWallets(gid)
const debts = useDebts(gid)
const goals = useGoals(gid)
const loading = computed(
  () => wallets.isPending.value || debts.isPending.value || goals.isPending.value,
)
const nw = computed(() =>
  netWorth(wallets.data.value ?? [], debts.data.value, goals.data.value ?? []),
)

/** Asset rows: each wallet, then receivables and separate goal savings when there are any. */
const rows = computed(() => {
  const list = [...(wallets.data.value ?? [])]
    .sort((a, b) => b.balance - a.balance)
    .map((w) => ({ key: `w${w.id}`, name: w.name, total: w.balance, to: 'wallets' }))
  if (nw.value.receivable > 0)
    list.push({
      key: 'recv',
      name: t('summary.worth.receivable'),
      total: nw.value.receivable,
      to: 'debts',
    })
  if (nw.value.separateGoals > 0)
    list.push({
      key: 'goals',
      name: t('summary.worth.goals'),
      total: nw.value.separateGoals,
      to: 'goals',
    })
  return list
})
const colors = computed(() => distinctColors(rows.value.map(() => '')))
const segments = computed(() =>
  allocationSegments(
    rows.value.map((r) => ({ name: r.name, total: r.total })),
    colors.value,
    token('color-category-default'),
  ),
)
const positive = computed(() => rows.value.reduce((s, r) => s + Math.max(0, r.total), 0))
const share = (n: number) => (positive.value > 0 ? Math.max(0, n) / positive.value : 0)
const barLabel = computed(() =>
  t('summary.worth.aria', {
    list: segments.value.map((s) => `${s.label} ${formatPercent(s.share)}`).join(', '),
  }),
)
</script>

<template>
  <GlassCard as="section" aria-labelledby="worth-title" data-test="networth-card">
    <h2 id="worth-title" class="text-lg text-fg">{{ t('summary.worth.title') }}</h2>
    <p class="mt-1 text-sm text-fg-muted">{{ t('summary.worth.desc') }}</p>
    <Skeleton v-if="loading" class="mt-2 h-10 w-48" />
    <p
      v-else
      data-test="networth-total"
      :class="[
        'mt-2 font-display text-[clamp(1.75rem,1.3rem+2vw,2.5rem)] leading-none font-semibold tabular-nums',
        nw.net < 0 ? 'text-expense' : 'text-fg',
      ]"
    >
      <AnimatedAmount :value="nw.net" />
    </p>

    <div v-if="loading" class="mt-5 flex flex-col gap-2">
      <Skeleton class="h-3" />
      <Skeleton v-for="i in 3" :key="i" rounded="inner" class="h-10" />
    </div>
    <template v-else>
      <div
        v-if="segments.length"
        class="mt-5 flex h-3 w-full gap-0.5 overflow-hidden rounded-full"
        role="img"
        :aria-label="barLabel"
      >
        <span
          v-for="(s, i) in segments"
          :key="s.label + i"
          class="h-full min-w-1 first:rounded-l-full last:rounded-r-full"
          :style="{ flexGrow: s.share, backgroundColor: s.color }"
        />
      </div>
      <ul class="mt-4 flex flex-col gap-1" :aria-label="t('summary.worth.assets')">
        <li
          v-for="(r, i) in rows"
          :key="r.key"
          class="flex min-w-0 items-center gap-3 py-1.5 text-sm"
        >
          <span
            class="size-2.5 shrink-0 rounded-full"
            :style="{ backgroundColor: colors[i] }"
            aria-hidden="true"
          />
          <span class="min-w-0 flex-1 truncate text-fg">{{ r.name }}</span>
          <span class="w-10 shrink-0 text-right text-xs text-fg-subtle tabular-nums">{{
            formatPercent(share(r.total))
          }}</span>
          <span
            :class="[
              'w-28 shrink-0 text-right font-semibold tabular-nums',
              r.total < 0 ? 'text-expense' : 'text-fg',
            ]"
            >{{ formatRupiah(r.total) }}</span
          >
        </li>
        <li
          v-if="nw.payable > 0"
          class="flex min-w-0 items-center gap-3 border-t border-glass-border pt-2.5 text-sm"
          data-test="networth-payable"
        >
          <span class="size-2.5 shrink-0 rounded-full bg-expense" aria-hidden="true" />
          <span class="min-w-0 flex-1 truncate text-fg">{{ t('summary.worth.payable') }}</span>
          <span class="w-28 shrink-0 text-right font-semibold text-expense tabular-nums"
            >−{{ formatRupiah(nw.payable) }}</span
          >
        </li>
      </ul>
      <nav
        class="mt-4 flex flex-wrap gap-x-4 gap-y-2 text-sm"
        :aria-label="t('summary.worth.links')"
      >
        <RouterLink
          v-for="l in [
            { to: 'wallets', label: t('nav.wallets') },
            { to: 'debts', label: t('nav.debts') },
            { to: 'goals', label: t('nav.goals') },
          ]"
          :key="l.to"
          :to="{ name: l.to }"
          class="inline-flex items-center gap-1 font-medium text-fg-muted hover:text-fg"
        >
          {{ l.label }}
          <ArrowRight :size="14" :stroke-width="1.75" aria-hidden="true" />
        </RouterLink>
      </nav>
    </template>
  </GlassCard>
</template>
