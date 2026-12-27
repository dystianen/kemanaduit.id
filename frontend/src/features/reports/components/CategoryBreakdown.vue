<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ChevronRight } from 'lucide-vue-next'
import { computed, onMounted, ref } from 'vue'
import { RouterLink, type RouteLocationRaw } from 'vue-router'
import type { CategoryTotal } from '@/shared/api/types'
import { token, withAlpha } from '@/shared/lib/color'
import { formatRupiah, formatRupiahShort } from '@/shared/lib/format'
import { prefersReducedMotion } from '@/shared/lib/motion'
import { allocationSegments, formatPercent } from '../lib/series'

/**
 * Ranked category list (icon, name, share, amount, progress relative to the largest),
 * optionally topped by a segmented allocation bar. Plain HTML/CSS, no chart library.
 */
const props = defineProps<{
  items: CategoryTotal[]
  /** One colour per item (same order), from `distinctColors`. */
  colors: string[]
  showAllocation: boolean
  tone: 'expense' | 'income'
  /** Period shown: each category then opens its transactions (filtered) in this range. */
  range?: { from: string; to: string }
}>()
const { t } = useI18n()

const reduced = prefersReducedMotion()
/** Fills start at 0 and grow once on first show (then tween on data changes). */
const shown = ref(reduced)
const intro = ref(!reduced)
onMounted(() => {
  if (reduced) return
  requestAnimationFrame(() =>
    requestAnimationFrame(() => {
      shown.value = true
      window.setTimeout(() => (intro.value = false), 700 + props.items.length * 40)
    }),
  )
})

const total = computed(() => props.items.reduce((s, c) => s + Math.max(0, c.total), 0))
const max = computed(() => Math.max(0, ...props.items.map((c) => c.total)))
const segments = computed(() =>
  allocationSegments(props.items, props.colors, token('color-category-default')),
)

const active = ref<number | null>(null)
const activeSegment = computed(() =>
  active.value == null ? -1 : segments.value.findIndex((s) => s.indices.includes(active.value!)),
)

const listLabel = computed(() =>
  t(props.tone === 'expense' ? 'summary.perCategoryExpense' : 'summary.perCategoryIncome'),
)
const barLabel = computed(() =>
  t(props.tone === 'expense' ? 'summary.allocationExpense' : 'summary.allocationIncome', {
    list: segments.value.map((s) => `${s.label} ${formatPercent(s.share)}`).join(', '),
  }),
)

/** Transactions of one category in the period; uncategorized ones have no filter to land on. */
function txLink(c: CategoryTotal): RouteLocationRaw | null {
  if (c.category_id == null || !props.range) return null
  return {
    name: 'transactions',
    query: {
      kind: props.tone,
      category: String(c.category_id),
      from: props.range.from,
      to: props.range.to,
    },
  }
}

const share = (n: number) => (total.value ? n / total.value : 0)
const fillWidth = (n: number) => (shown.value && max.value ? `${(n / max.value) * 100}%` : '0%')
const tile = (color: string) => ({ backgroundColor: withAlpha(color, 0.14) })
</script>

<template>
  <div class="flex flex-col gap-5">
    <div
      v-if="showAllocation && segments.length"
      class="flex h-3 w-full gap-0.5 overflow-hidden rounded-full"
      role="img"
      :aria-label="barLabel"
    >
      <span
        v-for="(s, i) in segments"
        :key="s.label + i"
        class="segment h-full min-w-1 first:rounded-l-full last:rounded-r-full"
        :style="{
          flexGrow: s.share,
          backgroundColor: s.color,
          opacity: activeSegment === -1 || activeSegment === i ? 1 : 0.28,
        }"
      />
    </div>

    <ul class="flex flex-col gap-1" :aria-label="listLabel">
      <li
        v-for="(c, i) in items"
        :key="c.category_id ?? 'none'"
        @mouseenter="active = i"
        @mouseleave="active = null"
      >
        <component
          :is="txLink(c) ? RouterLink : 'div'"
          :to="txLink(c) ?? undefined"
          :tabindex="txLink(c) ? undefined : showAllocation ? 0 : undefined"
          :aria-label="txLink(c) ? t('summary.openCategory', { name: c.name }) : undefined"
          :data-test="txLink(c) ? 'category-link' : undefined"
          :class="[
            'row -mx-2 flex min-w-0 items-center gap-3 rounded-control px-2 py-2.5 transition-colors',
            txLink(c) ? 'hover:bg-glass focus-visible:bg-glass' : 'cursor-default',
            active === i ? 'bg-glass' : '',
          ]"
          @focus="active = i"
          @blur="active = null"
        >
          <span
            class="grid size-10 shrink-0 place-items-center rounded-control text-lg"
            :style="tile(colors[i] ?? '')"
            aria-hidden="true"
          >
            {{ c.icon }}
          </span>
          <div class="min-w-0 flex-1">
            <div class="flex min-w-0 items-baseline gap-2">
              <span class="min-w-0 truncate text-sm font-semibold text-fg">{{ c.name }}</span>
              <span class="shrink-0 text-xs text-fg-muted tabular-nums">
                {{ formatPercent(share(c.total)) }}
              </span>
              <span
                class="ml-auto shrink-0 pl-2 text-right text-sm font-semibold text-fg tabular-nums"
                :title="formatRupiah(c.total)"
              >
                {{ formatRupiahShort(c.total) }}
              </span>
            </div>
            <div
              class="mt-2 h-1 w-full overflow-hidden rounded-full bg-glass-strong"
              aria-hidden="true"
            >
              <div
                :class="['h-full rounded-full', reduced ? '' : 'fill']"
                :style="{
                  width: fillWidth(c.total),
                  backgroundColor: colors[i],
                  transitionDelay: intro ? `${i * 40}ms` : '0ms',
                }"
              />
            </div>
          </div>
          <ChevronRight
            v-if="txLink(c)"
            class="-mr-1 shrink-0 text-fg-subtle"
            :size="16"
            :stroke-width="1.75"
            aria-hidden="true"
          />
        </component>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.fill {
  transition: width 700ms var(--ease-out);
}

.segment {
  transition:
    flex-grow 500ms var(--ease-out),
    opacity var(--duration-fast) var(--ease-out);
}

.row:focus-visible {
  outline: 2px solid var(--color-accent);
  outline-offset: 0;
}
</style>
