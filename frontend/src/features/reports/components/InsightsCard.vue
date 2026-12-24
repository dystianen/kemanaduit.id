<script setup lang="ts">
import { Lightbulb } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Insight } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate, type DateRange } from '@/shared/lib/period'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useInsights } from '../api'

const props = defineProps<{ gid: number | null | undefined; range: DateRange }>()
const { t, locale } = useI18n()

const query = useInsights(
  () => props.gid,
  () => props.range,
)
const data = computed(() => query.data.value)

const rp = formatRupiah
function icon(i: Insight): string {
  switch (i.type) {
    case 'total_change':
      return i.pct >= 0 ? '📈' : '📉'
    case 'savings':
      return '💰'
    case 'overspent':
      return '⚠️'
    case 'category_up':
    case 'category_down':
    case 'top_category':
      return i.icon
    case 'habit':
      return '☕'
    case 'weekend':
      return '🎉'
    case 'biggest':
      return '💸'
  }
}
function text(i: Insight): string {
  switch (i.type) {
    case 'total_change':
      return i.pct >= 0
        ? t('insights.total_change_up', { pct: i.pct, before: rp(i.before), now: rp(i.now) })
        : t('insights.total_change_down', { pct: -i.pct, before: rp(i.before), now: rp(i.now) })
    case 'savings':
      return t('insights.savings', { pct: i.pct })
    case 'overspent':
      return t('insights.overspent', { gap: rp(i.gap) })
    case 'category_up':
      return i.pct == null
        ? t('insights.category_new', { name: i.name, now: rp(i.now) })
        : t('insights.category_up', {
            name: i.name,
            pct: i.pct,
            before: rp(i.before),
            now: rp(i.now),
          })
    case 'category_down':
      return t('insights.category_down', {
        name: i.name,
        pct: -i.pct,
        before: rp(i.before),
        now: rp(i.now),
      })
    case 'top_category':
      return t('insights.top_category', { name: i.name, total: rp(i.total), share: i.share })
    case 'habit':
      return t('insights.habit', { note: i.note, count: i.count, total: rp(i.total) })
    case 'weekend':
      return t('insights.weekend', {
        ratio: (i.ratio_x10 / 10).toLocaleString(locale.value === 'en' ? 'en-GB' : 'id-ID', {
          maximumFractionDigits: 1,
        }),
        we: rp(i.weekend_avg),
        wd: rp(i.weekday_avg),
      })
    case 'biggest':
      return t('insights.biggest', {
        what: i.note.trim() || i.category || '-',
        amount: rp(i.amount),
        date: formatShortDate(i.date),
      })
  }
}
/** Left accent: red for spending more, green for spending less / saving. */
const tone = (i: Insight) =>
  (i.type === 'total_change' && i.pct > 0) || i.type === 'overspent' || i.type === 'category_up'
    ? 'border-expense'
    : (i.type === 'total_change' && i.pct < 0) || i.type === 'category_down' || i.type === 'savings'
      ? 'border-income'
      : 'border-glass-border'
</script>

<template>
  <GlassCard as="section" aria-labelledby="insights-title" data-test="insights-card">
    <div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
      <h2 id="insights-title" class="flex items-center gap-2 text-xl text-fg">
        <Lightbulb :size="20" :stroke-width="1.75" class="text-accent" aria-hidden="true" />
        {{ t('insights.title') }}
      </h2>
      <p v-if="data" class="text-xs text-fg-subtle">
        {{
          t('insights.vs', {
            from: formatShortDate(data.prev_from),
            to: formatShortDate(data.prev_to),
          })
        }}
      </p>
    </div>
    <div v-if="query.isPending.value" class="flex flex-col gap-2">
      <Skeleton v-for="n in 3" :key="n" class="h-12" rounded="inner" />
    </div>
    <p v-else-if="query.isError.value" class="text-sm text-fg-muted">
      {{ t('insights.loadFailed') }}
    </p>
    <p v-else-if="!data?.items.length" class="text-sm text-fg-muted">{{ t('insights.empty') }}</p>
    <ul v-else class="grid gap-2 md:grid-cols-2">
      <li
        v-for="(i, n) in data.items"
        :key="n"
        data-test="insight"
        :class="['flex items-start gap-3 rounded-inner border-l-2 bg-glass px-3 py-2.5', tone(i)]"
      >
        <span class="text-lg leading-6" aria-hidden="true">{{ icon(i) }}</span>
        <p class="text-sm leading-6 text-fg">{{ text(i) }}</p>
      </li>
    </ul>
    <p class="mt-4 text-xs text-fg-subtle">{{ t('insights.botTip') }}</p>
  </GlassCard>
</template>
