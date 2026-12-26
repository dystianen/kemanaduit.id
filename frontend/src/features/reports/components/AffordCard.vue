<script setup lang="ts">
import { CircleCheck, CircleX, PiggyBank, ShoppingBag, TriangleAlert } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { ApiError } from '@/shared/api/client'
import type { Affordability } from '@/shared/api/types'
import { formatDate, formatRupiah } from '@/shared/lib/format'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { checkAfford } from '../api'

const props = defineProps<{ gid: number | undefined }>()
const { t } = useI18n()

const MAX = 1_000_000_000_000
const item = ref('')
const amountError = ref<string | null>(null)
const amount = useRupiahInput({ onChange: () => (amountError.value = null) })
const loading = ref(false)
const failed = ref<string | null>(null)
const result = ref<Affordability | null>(null)

// A different group has different money: drop the old answer.
watch(
  () => props.gid,
  () => {
    result.value = null
    failed.value = null
  },
)

async function onSubmit() {
  const a = amount.value()
  amountError.value = a != null && a > 0 && a <= MAX ? null : t('afford.amountInvalid')
  if (amountError.value || a == null || props.gid == null) return
  loading.value = true
  failed.value = null
  try {
    result.value = await checkAfford(props.gid, a, item.value.trim())
  } catch (e) {
    result.value = null
    failed.value = e instanceof ApiError ? e.message : t('afford.failed')
  } finally {
    loading.value = false
  }
}

const money = formatRupiah
const tone = computed(() => {
  switch (result.value?.verdict) {
    case 'yes':
      return { icon: CircleCheck, cls: 'bg-income/12 text-income border-income/30' }
    case 'careful':
      return { icon: TriangleAlert, cls: 'bg-warn/12 text-warn border-warn/30' }
    default:
      return { icon: CircleX, cls: 'bg-expense/12 text-expense border-expense/30' }
  }
})

const reasonText = computed(() => {
  const r = result.value
  if (!r) return ''
  const until = formatDate(r.period_end)
  const cat = r.category?.name ?? ''
  switch (r.reason) {
    case 'fits':
      return t('afford.reason.fits', { free: money(r.free_after), until })
    case 'big_share':
      return t('afford.reason.bigShare', { free: money(r.free_before), until })
    case 'goals':
      return t('afford.reason.goals', { short: money(r.goals_short ?? 0) })
    case 'over_budget': {
      const b = r.budget
      const left = b ? Math.max(b.budget - b.spent, 0) : 0
      const over = b ? -b.left_after : 0
      return t('afford.reason.overBudget', { cat, left: money(left), over: money(over) })
    }
    case 'short':
      return t('afford.reason.short', { short: money(-r.free_after), until })
    default:
      return t('afford.reason.noBalance', { balance: money(r.balance - r.savings_locked) })
  }
})

const rows = computed(() => {
  const r = result.value
  if (!r) return []
  const list = [
    { key: 'balance', label: t('afford.rows.balance'), value: r.balance, sign: '' },
    ...(r.savings_locked > 0
      ? [{ key: 'savings', label: t('afford.rows.savings'), value: r.savings_locked, sign: '−' }]
      : []),
    {
      key: 'spend',
      label: t('afford.rows.spend', {
        days: r.days_left,
        daily: money(r.daily_spend),
      }),
      value: r.expected_spend,
      sign: '−',
    },
  ]
  if (r.debts_due > 0)
    list.push({ key: 'debts', label: t('afford.rows.debts'), value: r.debts_due, sign: '−' })
  if (r.bills_due > 0)
    list.push({ key: 'bills', label: t('afford.rows.bills'), value: r.bills_due, sign: '−' })
  return list
})

const goals = computed(() => result.value?.goals ?? [])
const planned = computed(() => goals.value.filter((g) => !g.overdue))
</script>

<template>
  <GlassCard as="section" class="@container" aria-labelledby="afford-title" data-test="afford-card">
    <div class="flex items-start gap-3">
      <span
        class="grid size-11 shrink-0 place-items-center rounded-control bg-accent/15 text-accent"
        aria-hidden="true"
      >
        <ShoppingBag :size="20" :stroke-width="1.75" />
      </span>
      <div class="min-w-0">
        <h2 id="afford-title" class="text-lg text-fg">{{ t('afford.title') }}</h2>
        <p class="mt-1 text-sm text-fg-muted">{{ t('afford.subtitle') }}</p>
      </div>
    </div>

    <form
      class="mt-4 grid grid-cols-2 gap-3 @2xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] @2xl:items-start"
      novalidate
      data-test="afford-form"
      @submit.prevent="onSubmit"
    >
      <AppInput
        v-model="item"
        :label="t('afford.item')"
        :placeholder="t('afford.itemPlaceholder')"
        maxlength="80"
        autocomplete="off"
        data-test="afford-item"
      />
      <AppInput
        v-model="amount.model.value"
        :label="t('afford.price')"
        prefix="Rp"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="tabular-nums"
        data-test="afford-amount"
        :error="amountError"
        @input.capture="amount.onInput"
      />
      <AppButton
        type="submit"
        variant="accent"
        class="col-span-2 @2xl:col-span-1 @2xl:mt-[1.625rem] @2xl:px-7"
        :loading="loading"
      >
        {{ t('afford.check') }}
      </AppButton>
    </form>

    <p v-if="failed" class="mt-4 text-sm text-expense" role="alert">{{ failed }}</p>

    <div
      v-if="result"
      class="mt-4 flex flex-col gap-3"
      aria-live="polite"
      data-test="afford-result"
    >
      <div :class="['flex items-start gap-3 rounded-inner border px-3 py-3', tone.cls]">
        <component :is="tone.icon" :size="22" :stroke-width="1.75" class="mt-0.5 shrink-0" />
        <div class="min-w-0">
          <p class="font-semibold" data-test="afford-verdict">
            {{ t(`afford.verdict.${result.verdict}`) }}
          </p>
          <p class="mt-0.5 text-sm text-fg">{{ reasonText }}</p>
        </div>
      </div>

      <dl class="flex flex-col gap-1.5 rounded-inner bg-glass px-3 py-3 text-sm">
        <div v-for="r in rows" :key="r.key" class="flex items-baseline justify-between gap-3">
          <dt class="min-w-0 text-fg-muted">{{ r.label }}</dt>
          <dd class="shrink-0 text-fg tabular-nums">{{ r.sign }}{{ money(r.value) }}</dd>
        </div>
        <div
          class="mt-1 flex items-baseline justify-between gap-3 border-t border-glass-border pt-2 font-semibold"
        >
          <dt class="text-fg">{{ t('afford.rows.free') }}</dt>
          <dd
            :class="['shrink-0 tabular-nums', result.free_before < 0 ? 'text-expense' : 'text-fg']"
          >
            {{ money(result.free_before) }}
          </dd>
        </div>
        <div
          v-if="result.free_after !== result.free_before"
          class="flex items-baseline justify-between gap-3"
          data-test="afford-after"
        >
          <dt class="min-w-0 text-fg-muted">{{ t('afford.rows.after') }}</dt>
          <dd
            :class="['shrink-0 tabular-nums', result.free_after < 0 ? 'text-expense' : 'text-fg']"
          >
            {{ money(result.free_after) }}
          </dd>
        </div>
        <div
          v-if="result.budget && result.reason !== 'over_budget'"
          class="flex items-baseline justify-between gap-3"
        >
          <dt class="min-w-0 text-fg-muted">
            {{ t('afford.rows.budget', { cat: result.category?.name ?? '' }) }}
          </dt>
          <dd class="shrink-0 text-fg tabular-nums">{{ money(result.budget.left_after) }}</dd>
        </div>
      </dl>

      <section
        v-if="goals.length"
        class="rounded-inner bg-glass px-3 py-3 text-sm"
        aria-labelledby="afford-goals-title"
        data-test="afford-goals"
      >
        <h3 id="afford-goals-title" class="flex items-center gap-1.5 font-semibold text-fg">
          <PiggyBank :size="16" :stroke-width="1.75" class="text-accent" aria-hidden="true" />
          {{ t('afford.goals.title') }}
        </h3>
        <ul class="mt-2 flex flex-col gap-1.5">
          <li
            v-for="g in goals"
            :key="g.name"
            class="flex items-baseline justify-between gap-3"
            data-test="afford-goal"
          >
            <span class="flex min-w-0 items-baseline gap-2 text-fg-muted">
              <span class="shrink-0 text-base leading-none" aria-hidden="true">{{ g.icon }}</span>
              <span class="min-w-0 truncate">
                {{ g.name }}
                <span class="text-xs text-fg-subtle">
                  · {{ t('afford.goals.deadline', { date: formatDate(g.deadline) }) }}
                </span>
              </span>
            </span>
            <span v-if="!g.overdue" class="shrink-0 text-fg tabular-nums">{{
              money(g.share)
            }}</span>
            <RouterLink
              v-else
              :to="{ name: 'goals' }"
              class="shrink-0 text-xs font-semibold text-warn hover:underline"
            >
              {{ t('afford.goals.overdue') }} · {{ t('afford.goals.fix') }}
            </RouterLink>
          </li>
        </ul>
        <p
          v-if="planned.length"
          :class="['mt-2 text-xs', (result.goals_short ?? 0) > 0 ? 'text-warn' : 'text-fg-subtle']"
        >
          {{
            (result.goals_short ?? 0) > 0
              ? t('afford.goals.short', { amount: money(result.goals_short ?? 0) })
              : t('afford.goals.covered')
          }}
        </p>
      </section>

      <p v-if="result.no_history" class="text-xs text-fg-subtle">{{ t('afford.noHistory') }}</p>

      <RouterLink
        v-if="result.verdict === 'no'"
        :to="{ name: 'goals' }"
        class="inline-flex items-center gap-2 self-start text-sm font-semibold text-accent hover:underline"
        data-test="afford-goal-link"
      >
        <PiggyBank :size="16" :stroke-width="1.75" aria-hidden="true" />
        {{ t('afford.saveFirst') }}
      </RouterLink>
    </div>
  </GlassCard>
</template>
