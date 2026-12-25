<script setup lang="ts">
import { ArrowRight, Target } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import type { DateRange } from '@/shared/lib/period'
import { formatRupiah } from '@/shared/lib/format'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useBudgets } from '../api'

const props = defineProps<{
  gid: number | undefined
  range: DateRange
  /** Phones: render nothing while no budget is set (fewer empty cards). */
  hideEmptyOnMobile?: boolean
}>()
const { t } = useI18n()

const budgets = useBudgets(
  () => props.gid,
  () => props.range,
)

const rows = computed(() =>
  (budgets.data.value ?? []).map((b) => {
    const pct = b.budget > 0 ? Math.round((b.spent / b.budget) * 100) : 0
    const tone = pct >= 100 ? 'over' : pct >= 80 ? 'warn' : 'ok'
    return { ...b, pct, tone, width: Math.min(pct, 100) }
  }),
)
</script>

<template>
  <GlassCard
    as="section"
    aria-labelledby="budgets-title"
    data-test="budget-card"
    :class="hideEmptyOnMobile && !budgets.isPending.value && rows.length === 0 && 'max-md:hidden'"
  >
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <h2 id="budgets-title" class="text-lg text-fg">{{ t('overview.budgetsTitle') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('overview.budgetsPeriod') }}</p>
      </div>
      <RouterLink
        :to="{ name: 'categories' }"
        class="grid size-11 shrink-0 place-items-center rounded-control bg-fg text-on-accent transition-[filter,scale] hover:brightness-95 active:scale-[0.97]"
        :aria-label="t('overview.budgetsManage')"
      >
        <ArrowRight :size="18" :stroke-width="1.75" />
      </RouterLink>
    </div>

    <div v-if="budgets.isPending.value" class="mt-4 flex flex-col gap-2">
      <Skeleton v-for="i in 2" :key="i" rounded="inner" class="h-16" />
    </div>

    <div
      v-else-if="rows.length === 0"
      class="mt-4 flex items-start gap-3 rounded-inner bg-glass px-3 py-3"
      data-test="budget-empty"
    >
      <span
        class="grid size-10 shrink-0 place-items-center rounded-control bg-accent/15 text-accent"
        aria-hidden="true"
      >
        <Target :size="18" :stroke-width="1.75" />
      </span>
      <div class="min-w-0">
        <p class="text-sm text-fg-muted">{{ t('overview.budgetsEmpty') }}</p>
        <RouterLink
          :to="{ name: 'categories' }"
          class="mt-1 inline-flex h-9 items-center text-sm font-semibold text-accent hover:underline"
        >
          {{ t('overview.budgetsSetup') }}
        </RouterLink>
      </div>
    </div>

    <ul v-else class="mt-4 flex flex-col gap-2">
      <li
        v-for="b in rows"
        :key="b.category_id"
        class="rounded-inner bg-glass px-3 py-2.5"
        data-test="budget-row"
      >
        <div class="flex min-w-0 items-center gap-2">
          <span class="text-base leading-none" aria-hidden="true">{{ b.icon }}</span>
          <p class="min-w-0 flex-1 truncate text-sm font-semibold text-fg">{{ b.name }}</p>
          <span
            :class="[
              'shrink-0 text-xs font-semibold tabular-nums',
              b.tone === 'over'
                ? 'text-expense'
                : b.tone === 'warn'
                  ? 'text-warn'
                  : 'text-fg-muted',
            ]"
          >
            {{ b.pct }}%
          </span>
        </div>
        <div
          class="mt-2 h-1.5 overflow-hidden rounded-full bg-glass-strong"
          role="progressbar"
          :aria-valuenow="b.pct"
          aria-valuemin="0"
          aria-valuemax="100"
          :aria-label="
            t('overview.budgetAria', {
              name: b.name,
              spent: formatRupiah(b.spent),
              budget: formatRupiah(b.budget),
              pct: b.pct,
            })
          "
        >
          <div
            :class="[
              'h-full origin-left rounded-full transition-[width] duration-500',
              b.tone === 'over' ? 'bg-expense' : b.tone === 'warn' ? 'bg-warn' : 'bg-accent',
            ]"
            :style="{ width: `${b.width}%` }"
          />
        </div>
        <div class="mt-1.5 flex justify-between gap-2 text-xs text-fg-subtle tabular-nums">
          <span>
            {{ formatRupiah(b.spent) }}
            {{ t('overview.budgetOf', { amount: formatRupiah(b.budget) }) }}
          </span>
          <span :class="b.tone === 'over' && 'text-expense'">
            {{
              b.spent <= b.budget
                ? t('overview.budgetLeft', { amount: formatRupiah(b.budget - b.spent) })
                : t('overview.budgetOver', { amount: formatRupiah(b.spent - b.budget) })
            }}
          </span>
        </div>
      </li>
    </ul>
  </GlassCard>
</template>
