<script setup lang="ts">
import { Check, Coffee, Flame, Star } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { DayState } from '@/shared/api/types'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useGroupProgress, useProgress } from '../api'
import { titleKey } from '../lib'

/** Level, XP and recording streak (Overview); in a shared group also each member's streak. */
const props = defineProps<{ gid?: number | null; shared: boolean; userId?: number }>()
const { t, locale } = useI18n()

const progress = useProgress()
const board = useGroupProgress(
  () => props.gid,
  () => props.shared,
)

const p = computed(() => progress.data.value)
const pct = computed(() => {
  const v = p.value
  if (!v) return 0
  const span = v.next_level_xp - v.level_xp
  return span > 0 ? Math.min(100, Math.round(((v.xp - v.level_xp) / span) * 100)) : 0
})
const title = computed(() => (p.value ? t(`progress.titles.${titleKey(p.value.level)}`) : ''))

const hint = computed(() => {
  const v = p.value
  if (!v) return ''
  if (v.today_done) return t('progress.todayDone')
  return v.streak > 0 ? t('progress.keepGoing') : t('progress.start')
})

/** Two letters, so Senin, Selasa and Sabtu don't all read "S". */
function weekday(iso: string) {
  const short = t('progress.weekdays').split(',')
  return short[new Date(`${iso}T00:00:00`).getDay()] ?? ''
}

/** The calendar week (Mon–Sun) runs past today: today is the last day that isn't upcoming. */
const todayIso = computed(() => p.value?.week.filter((d) => d.state !== 'upcoming').at(-1)?.day)

function dayLabel(iso: string, state: DayState) {
  const date = new Date(`${iso}T00:00:00`).toLocaleDateString(locale.value, {
    weekday: 'long',
    day: 'numeric',
    month: 'short',
  })
  return `${date}: ${t(`progress.day.${state}`)}`
}

const members = computed(() => (props.shared ? (board.data.value ?? []) : []))
</script>

<template>
  <GlassCard as="section" aria-labelledby="progress-title" class="flex flex-col gap-4">
    <h2 id="progress-title" class="sr-only">{{ t('progress.title') }}</h2>
    <template v-if="progress.isPending.value">
      <Skeleton class="h-12 w-full" />
      <Skeleton class="h-10 w-full" />
    </template>
    <p v-else-if="progress.isError.value || !p" class="text-sm text-fg-muted">
      {{ t('progress.loadFailed') }}
    </p>
    <template v-else>
      <div class="flex items-center justify-between gap-3">
        <div class="flex min-w-0 items-center gap-3">
          <span
            class="grid size-11 shrink-0 place-items-center rounded-full bg-accent text-on-accent"
            aria-hidden="true"
          >
            <Star :size="20" :stroke-width="2" fill="currentColor" />
          </span>
          <div class="min-w-0">
            <p class="truncate text-[15px] font-semibold text-fg" data-test="progress-level">
              {{ t('progress.level', { level: p.level }) }} · {{ title }}
            </p>
            <p class="text-xs text-fg-muted tabular-nums">
              {{ t('progress.toNext', { n: p.next_level_xp - p.xp, level: p.level + 1 }) }}
            </p>
          </div>
        </div>
        <div
          :class="[
            'flex shrink-0 items-center gap-1.5 rounded-full px-3 py-1.5',
            p.streak > 0 ? 'bg-accent/15 text-accent' : 'bg-glass-strong text-fg-subtle',
          ]"
          data-test="progress-streak"
          :aria-label="t('progress.streakAria', { n: p.streak }, p.streak)"
        >
          <Flame :size="18" :stroke-width="2" aria-hidden="true" />
          <span class="font-display text-lg leading-none font-semibold tabular-nums">{{
            p.streak
          }}</span>
          <span class="text-xs font-medium">{{ t('progress.days', p.streak) }}</span>
        </div>
      </div>

      <div>
        <div
          class="h-2 overflow-hidden rounded-full bg-glass-strong"
          role="progressbar"
          :aria-valuenow="p.xp"
          :aria-valuemin="p.level_xp"
          :aria-valuemax="p.next_level_xp"
          :aria-label="t('progress.xpAria', { xp: p.xp, next: p.next_level_xp })"
        >
          <div
            class="h-full rounded-full bg-accent transition-[width] duration-700"
            :style="{ width: `${pct}%` }"
          />
        </div>
        <p class="mt-1.5 text-xs text-fg-subtle tabular-nums">
          {{ p.xp }} / {{ p.next_level_xp }} XP
        </p>
      </div>

      <ol class="grid grid-cols-7 gap-1" :aria-label="t('progress.weekAria')">
        <li
          v-for="d in p.week"
          :key="d.day"
          class="flex flex-col items-center gap-1"
          :aria-label="dayLabel(d.day, d.state)"
          :aria-current="d.day === todayIso ? 'date' : undefined"
        >
          <span
            :class="[
              'grid size-8 place-items-center rounded-full',
              d.state === 'done' && 'bg-fg text-on-accent',
              d.state === 'off' && 'bg-fg/15 text-fg',
              d.state === 'missed' && 'bg-glass-strong',
              d.state === 'pending' && 'border-2 border-dashed border-accent/60',
              d.state === 'upcoming' && 'border border-glass-border bg-glass',
            ]"
            aria-hidden="true"
          >
            <Check v-if="d.state === 'done'" :size="16" :stroke-width="2.5" />
            <Coffee v-else-if="d.state === 'off'" :size="14" :stroke-width="2" />
          </span>
          <span
            :class="[
              'text-[11px]',
              d.day === todayIso ? 'font-bold text-accent' : 'text-fg-subtle',
            ]"
            aria-hidden="true"
            data-test="weekday"
            >{{ weekday(d.day) }}</span
          >
        </li>
      </ol>

      <div>
        <p class="text-sm text-fg">{{ hint }}</p>
        <p class="mt-0.5 flex items-center gap-1.5 text-xs text-fg-subtle">
          <Coffee :size="12" :stroke-width="2" aria-hidden="true" />
          {{ p.day_off_used ? t('progress.dayOffUsed') : t('progress.dayOffLeft') }}
        </p>
      </div>

      <div v-if="members.length > 1" class="border-t border-glass-border pt-4">
        <h3 class="text-sm font-semibold text-fg">{{ t('progress.groupTitle') }}</h3>
        <ul class="mt-2 flex flex-col gap-1.5" data-test="progress-board">
          <li v-for="m in members" :key="m.user_id" class="flex items-center gap-3 text-sm">
            <span class="min-w-0 flex-1 truncate text-fg">
              {{ m.display_name
              }}<span v-if="m.user_id === userId" class="text-fg-subtle">
                ({{ t('progress.you') }})</span
              >
            </span>
            <span class="text-xs text-fg-subtle tabular-nums">{{
              t('progress.levelShort', { level: m.level })
            }}</span>
            <span
              :class="[
                'inline-flex w-14 items-center justify-end gap-1 font-semibold tabular-nums',
                m.today_done ? 'text-accent' : 'text-fg-muted',
              ]"
              :aria-label="t('progress.streakAria', { n: m.streak }, m.streak)"
            >
              <Flame :size="14" :stroke-width="2" aria-hidden="true" />{{ m.streak }}
            </span>
          </li>
        </ul>
      </div>

      <details class="group text-sm text-fg-muted">
        <summary class="cursor-pointer font-medium text-fg-muted hover:text-fg">
          {{ t('progress.howTitle') }}
        </summary>
        <ul class="mt-2 list-disc space-y-1 pl-5">
          <li>{{ t('progress.how.record') }}</li>
          <li>{{ t('progress.how.streak') }}</li>
          <li>{{ t('progress.how.saving') }}</li>
          <li>{{ t('progress.how.bill') }}</li>
          <li>{{ t('progress.how.budget') }}</li>
          <li>{{ t('progress.how.dayOff') }}</li>
        </ul>
      </details>
    </template>
  </GlassCard>
</template>
