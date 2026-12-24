<script setup lang="ts">
import { ArrowRight, Target } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useGoals } from '@/features/goals/api'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate } from '@/shared/lib/period'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { formatPercent } from '../lib/series'

/** Progress of every savings goal, closest to done first. */
const props = defineProps<{ gid: number | null | undefined }>()
const { t } = useI18n()
const goals = useGoals(() => props.gid)

const ratio = (saved: number, target: number) =>
  target > 0 ? Math.min(1, Math.max(0, saved / target)) : 0
const items = computed(() =>
  [...(goals.data.value ?? [])]
    .map((g) => ({ ...g, ratio: ratio(g.saved_amount, g.target_amount) }))
    .sort((a, b) => b.ratio - a.ratio),
)
const saved = computed(() => items.value.reduce((s, g) => s + Math.max(0, g.saved_amount), 0))
const target = computed(() => items.value.reduce((s, g) => s + g.target_amount, 0))
</script>

<template>
  <GlassCard as="section" aria-labelledby="goals-progress-title" data-test="goals-progress-card">
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <h2 id="goals-progress-title" class="text-lg text-fg">
          {{ t('summary.goals.title') }}
        </h2>
        <p v-if="items.length" class="mt-1 text-sm text-fg-muted">
          {{
            t('summary.goals.total', {
              saved: formatRupiah(saved),
              target: formatRupiah(target),
            })
          }}
        </p>
      </div>
      <RouterLink
        :to="{ name: 'goals' }"
        class="grid size-11 shrink-0 place-items-center rounded-control bg-fg text-on-accent transition-[filter,scale] hover:brightness-95 active:scale-[0.97]"
        :aria-label="t('summary.goals.manage')"
      >
        <ArrowRight :size="18" :stroke-width="1.75" />
      </RouterLink>
    </div>
    <div v-if="goals.isPending.value" class="mt-4 flex flex-col gap-3">
      <Skeleton v-for="i in 2" :key="i" rounded="inner" class="h-14" />
    </div>
    <div
      v-else-if="!items.length"
      class="mt-4 flex items-center gap-3 rounded-inner bg-glass px-4 py-4 text-sm text-fg-muted"
    >
      <Target :size="20" :stroke-width="1.75" class="shrink-0" aria-hidden="true" />
      <p class="min-w-0 flex-1">{{ t('summary.goals.empty') }}</p>
      <RouterLink
        :to="{ name: 'goals' }"
        class="shrink-0 font-semibold text-accent hover:underline"
        >{{ t('summary.goals.add') }}</RouterLink
      >
    </div>
    <ul v-else class="mt-4 flex flex-col gap-4">
      <li v-for="g in items" :key="g.id" data-test="goal-progress-row">
        <div class="flex min-w-0 items-baseline gap-2 text-sm">
          <span aria-hidden="true">{{ g.icon }}</span>
          <span class="min-w-0 flex-1 truncate font-semibold text-fg">{{ g.name }}</span>
          <span class="shrink-0 font-semibold text-fg tabular-nums">{{
            formatPercent(g.ratio)
          }}</span>
        </div>
        <div
          class="mt-1.5 h-2 overflow-hidden rounded-full bg-glass-strong"
          role="progressbar"
          :aria-valuenow="Math.round(g.ratio * 100)"
          aria-valuemin="0"
          aria-valuemax="100"
          :aria-label="g.name"
        >
          <div
            :class="['h-full rounded-full', g.ratio >= 1 ? 'bg-income' : 'bg-accent']"
            :style="{ width: `${g.ratio * 100}%` }"
          />
        </div>
        <p class="mt-1 text-xs text-fg-subtle tabular-nums">
          {{ formatRupiah(g.saved_amount) }} / {{ formatRupiah(g.target_amount) }}
          <template v-if="g.deadline">
            · {{ t('summary.goals.deadline', { date: formatShortDate(g.deadline) }) }}</template
          >
        </p>
      </li>
    </ul>
  </GlassCard>
</template>
