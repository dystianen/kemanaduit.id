<script setup lang="ts">
import { ChevronRight, Flag, TriangleAlert, Trophy } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { ApiError } from '@/shared/api/client'
import type { Challenge, ChallengeOffer } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useChallengeBoard, useChallenge, usePickChallenge } from '../api'

/**
 * Weekly savings challenge of the active group (Overview): pick one of three, then track it.
 * Personal and each family group have their own; in a family group every member's challenge
 * and spending pace is listed too.
 */
const props = defineProps<{
  gid?: number | null
  today: string
  /** Shared group: show the members' board. */
  groupName?: string | null
  userId?: number
}>()
const { t } = useI18n()
const toast = useToast()
const week = useChallenge(() => props.gid)
const pickMut = usePickChallenge(() => props.gid)
const board = useChallengeBoard(
  () => props.gid,
  () => !!props.groupName,
)
/** Members needing attention first (ahead of pace or over a cap). */
const members = computed(() =>
  [...(board.data.value ?? [])].sort(
    (a, b) =>
      Number(b.ahead_of_pace || !!b.challenge?.over) -
      Number(a.ahead_of_pace || !!a.challenge?.over),
  ),
)
const picking = ref<number | null>(null)

const w = computed(() => week.data.value)
const current = computed(() => w.value?.current ?? null)

const daysLeft = computed(() => {
  if (!w.value) return 0
  const end = new Date(`${w.value.week_end}T00:00:00`).getTime()
  const now = new Date(`${props.today}T00:00:00`).getTime()
  return Math.max(0, Math.round((end - now) / 86_400_000))
})

const isMoney = (o: ChallengeOffer) => o.kind !== 'no_spend' && o.kind !== 'record_days'
const isCap = (o: ChallengeOffer) => o.kind === 'category_cap' || o.kind === 'total_cap'

function title(o: ChallengeOffer) {
  const amount = formatRupiah(o.target)
  switch (o.kind) {
    case 'category_cap':
      return t('challenge.kind.category_cap', {
        cat: o.category?.name ?? t('challenge.aCategory'),
        amount,
      })
    case 'total_cap':
      return t('challenge.kind.total_cap', { amount })
    case 'save_goal':
      return t('challenge.kind.save_goal', { amount })
    default:
      return t(`challenge.kind.${o.kind}`, { n: o.target })
  }
}

function hint(o: ChallengeOffer) {
  if (isCap(o) && o.baseline > 0)
    return t('challenge.usually', { amount: formatRupiah(o.baseline) })
  // 0 also means "no history yet": no hint rather than a misleading one.
  if (o.kind === 'no_spend')
    return o.baseline > 0 ? t('challenge.usuallyDays', { n: o.baseline }, o.baseline) : ''
  if (o.kind === 'save_goal' || o.kind === 'record_days') return t(`challenge.hint.${o.kind}`)
  return ''
}

function pct(c: Challenge) {
  return Math.min(100, Math.round((c.current / c.target) * 100))
}

function statusLine(c: Challenge) {
  const fmt = (v: number) => (isMoney(c) ? formatRupiah(v) : String(v))
  if (c.status === 'won') return t('challenge.won', { xp: c.xp })
  if (c.status === 'lost') return t('challenge.lost')
  if (isCap(c))
    return c.over
      ? t('challenge.over', { spent: fmt(c.current), target: fmt(c.target) })
      : t('challenge.left', { left: fmt(c.target - c.current), spent: fmt(c.current) })
  return t('challenge.progress', { now: fmt(c.current), target: fmt(c.target) })
}

async function pick(i: number) {
  picking.value = i
  try {
    await pickMut.mutateAsync(i)
    toast.success(t('challenge.picked'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  } finally {
    picking.value = null
  }
}
</script>

<template>
  <GlassCard as="section" aria-labelledby="challenge-title" class="flex flex-col gap-4">
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <h2 id="challenge-title" class="flex items-center gap-2 text-lg text-fg">
          <Flag :size="18" :stroke-width="2" class="text-accent" aria-hidden="true" />
          {{ t('challenge.title') }}
        </h2>
        <p class="mt-0.5 text-sm text-fg-muted">
          {{
            current ? t('challenge.daysLeft', { n: daysLeft }, daysLeft) : t('challenge.pickDesc')
          }}
          <span v-if="groupName"> · {{ t('challenge.forGroup', { name: groupName }) }}</span>
        </p>
      </div>
    </div>

    <template v-if="week.isPending.value">
      <Skeleton class="h-16 w-full" />
      <Skeleton class="h-16 w-full" />
    </template>
    <p v-else-if="week.isError.value || !w" class="text-sm text-fg-muted">
      {{ t('challenge.loadFailed') }}
    </p>

    <div v-else-if="current" class="flex flex-col gap-3" data-test="challenge-current">
      <div class="flex items-start justify-between gap-3">
        <p class="min-w-0 font-semibold text-fg">
          <span v-if="current.category" class="mr-1.5" aria-hidden="true">{{
            current.category.icon
          }}</span>{{ title(current) }}
        </p>
        <span
          class="shrink-0 rounded-full bg-accent/15 px-2.5 py-1 text-xs font-semibold text-accent tabular-nums"
          >+{{ current.xp }} XP</span
        >
      </div>
      <div
        v-if="current.status === 'active'"
        class="h-2 overflow-hidden rounded-full bg-glass-strong"
        role="progressbar"
        :aria-valuenow="current.current"
        :aria-valuemin="0"
        :aria-valuemax="current.target"
        :aria-label="title(current)"
      >
        <div
          :class="[
            'h-full rounded-full transition-[width] duration-700',
            current.over ? 'bg-expense' : isCap(current) ? 'bg-fg' : 'bg-accent',
          ]"
          :style="{ width: `${pct(current)}%` }"
        />
      </div>
      <p
        :class="[
          'flex items-center gap-2 text-sm',
          current.status === 'won'
            ? 'font-semibold text-accent'
            : current.over || current.status === 'lost'
              ? 'text-expense'
              : 'text-fg-muted',
        ]"
        data-test="challenge-status"
      >
        <Trophy v-if="current.status === 'won'" :size="16" :stroke-width="2" aria-hidden="true" />
        {{ statusLine(current) }}
      </p>
    </div>

    <ul v-else class="flex flex-col gap-2" data-test="challenge-offers">
      <li v-for="(o, i) in w.offers" :key="`${o.kind}-${i}`">
        <button
          type="button"
          class="flex w-full items-center gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3 text-left transition-colors hover:border-fg/20 hover:bg-glass-strong disabled:opacity-60"
          :disabled="picking !== null"
          :aria-busy="picking === i"
          @click="pick(i)"
        >
          <span class="min-w-0 flex-1">
            <span class="block text-[15px] font-semibold text-fg"
              ><span v-if="o.category" class="mr-1.5" aria-hidden="true">{{ o.category.icon }}</span
              >{{ title(o) }}</span
            >
            <span class="mt-1 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-fg-subtle">
              <span
                class="rounded-full bg-accent/15 px-2 py-0.5 font-semibold text-accent tabular-nums"
                >+{{ o.xp }} XP</span
              >
              <span v-if="hint(o)">{{ hint(o) }}</span>
            </span>
          </span>
          <ChevronRight
            :size="18"
            :stroke-width="1.75"
            class="shrink-0 text-fg-subtle"
            aria-hidden="true"
          />
        </button>
      </li>
    </ul>

    <div v-if="groupName && members.length > 1" class="border-t border-glass-border pt-4">
      <h3 class="text-sm font-semibold text-fg">{{ t('challenge.boardTitle') }}</h3>
      <ul class="mt-3 flex flex-col gap-3" data-test="challenge-board">
        <li v-for="m in members" :key="m.user_id" class="flex flex-col gap-1.5">
          <div class="flex items-baseline justify-between gap-3 text-sm">
            <span class="min-w-0 truncate font-semibold text-fg">
              {{ m.display_name
              }}<span v-if="m.user_id === userId" class="font-normal text-fg-subtle">
                ({{ t('progress.you') }})</span
              >
            </span>
            <span class="shrink-0 text-xs text-fg-muted tabular-nums">{{
              t('challenge.spentWeek', { amount: formatRupiah(m.week_spent) })
            }}</span>
          </div>
          <template v-if="m.challenge">
            <p class="text-xs text-fg-muted">
              <span v-if="m.challenge.category" class="mr-1" aria-hidden="true">{{
                m.challenge.category.icon
              }}</span>{{ title(m.challenge) }}
            </p>
            <div
              v-if="m.challenge.status === 'active'"
              class="h-1.5 overflow-hidden rounded-full bg-glass-strong"
              aria-hidden="true"
            >
              <div
                :class="[
                  'h-full rounded-full',
                  m.challenge.over ? 'bg-expense' : isCap(m.challenge) ? 'bg-fg' : 'bg-accent',
                ]"
                :style="{ width: `${pct(m.challenge)}%` }"
              />
            </div>
            <p
              :class="[
                'text-xs',
                m.challenge.status === 'won'
                  ? 'font-semibold text-accent'
                  : m.challenge.over || m.challenge.status === 'lost'
                    ? 'text-expense'
                    : 'text-fg-subtle',
              ]"
            >
              {{ statusLine(m.challenge) }}
            </p>
          </template>
          <p v-else class="text-xs text-fg-subtle">{{ t('challenge.notPicked') }}</p>
          <p
            v-if="m.ahead_of_pace"
            class="flex items-start gap-1.5 rounded-control bg-expense/10 px-2.5 py-1.5 text-xs text-expense"
            data-test="pace-warning"
          >
            <TriangleAlert :size="14" :stroke-width="2" class="mt-px shrink-0" aria-hidden="true" />
            {{
              t('challenge.paceWarning', {
                name: m.display_name,
                usual: formatRupiah(m.usual_weekly),
              })
            }}
          </p>
        </li>
      </ul>
    </div>

    <p v-if="w?.last" class="border-t border-glass-border pt-3 text-xs text-fg-subtle">
      {{ t('challenge.lastWeek') }}: {{ title(w.last) }} ·
      <span :class="w.last.status === 'won' ? 'text-accent' : 'text-fg-muted'">{{
        w.last.status === 'won'
          ? t('challenge.wonShort', { xp: w.last.xp })
          : t('challenge.lostShort')
      }}</span>
    </p>
  </GlassCard>
</template>
