<script setup lang="ts">
import { ChevronLeft, ChevronRight } from 'lucide-vue-next'
import { computed } from 'vue'
import {
  fromIsoDate,
  periodLabel,
  periodRange,
  shiftPeriod,
  type Period,
} from '@/shared/lib/period'

export interface PeriodValue {
  period: Period
  /** Any `YYYY-MM-DD` inside the selected period. */
  anchor: string
}

const props = defineProps<{
  startDay: number
  /** Today (`YYYY-MM-DD`, user timezone): the › button stops at the current period. */
  today: string
}>()
const model = defineModel<PeriodValue>({ required: true })

const options: { value: Period; label: string }[] = [
  { value: 'day', label: 'Hari' },
  { value: 'week', label: 'Minggu' },
  { value: 'month', label: 'Bulan' },
  { value: 'year', label: 'Tahun' },
]

const range = computed(() =>
  periodRange(model.value.period, fromIsoDate(model.value.anchor), props.startDay),
)
const label = computed(() => periodLabel(model.value.period, range.value))
const atLatest = computed(() => range.value.to >= props.today)

function select(period: Period) {
  model.value = { period, anchor: props.today }
}
function shift(dir: -1 | 1) {
  model.value = {
    period: model.value.period,
    anchor: shiftPeriod(model.value.period, model.value.anchor, dir, props.startDay),
  }
}
</script>

<template>
  <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
    <div class="glass flex rounded-full p-1" role="radiogroup" aria-label="Jenis periode">
      <button
        v-for="o in options"
        :key="o.value"
        type="button"
        role="radio"
        :aria-checked="model.period === o.value"
        :class="[
          'h-11 flex-1 rounded-full px-4 text-sm font-semibold transition-colors sm:flex-none',
          model.period === o.value ? 'bg-fg text-bg' : 'text-fg-muted hover:text-fg',
        ]"
        @click="select(o.value)"
      >
        {{ o.label }}
      </button>
    </div>
    <div class="glass flex items-center gap-1 rounded-full p-1">
      <button
        type="button"
        class="grid size-11 shrink-0 place-items-center rounded-full text-fg transition-colors hover:bg-glass-strong"
        aria-label="Periode sebelumnya"
        @click="shift(-1)"
      >
        <ChevronLeft :size="20" :stroke-width="1.75" />
      </button>
      <span
        class="min-w-0 flex-1 truncate px-2 text-center font-display text-[15px] font-semibold text-fg tabular-nums sm:min-w-44"
        aria-live="polite"
      >
        {{ label }}
      </span>
      <button
        type="button"
        class="grid size-11 shrink-0 place-items-center rounded-full text-fg transition-colors hover:bg-glass-strong disabled:pointer-events-none disabled:opacity-30"
        aria-label="Periode berikutnya"
        :disabled="atLatest"
        @click="shift(1)"
      >
        <ChevronRight :size="20" :stroke-width="1.75" />
      </button>
    </div>
  </div>
</template>
