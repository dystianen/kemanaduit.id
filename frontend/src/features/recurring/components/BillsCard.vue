<script setup lang="ts">
import { ArrowRight, Check, ReceiptText } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { ApiError } from '@/shared/api/client'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate, type DateRange } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useRecordRecurring, useRecurring } from '../api'
import { billsFor, type Bill } from '../lib'

/** This period's bills and installments with a one-tap "pay" (the Overview checklist). */
const props = defineProps<{
  gid: number | null | undefined
  range: DateRange
  /** `YYYY-MM-DD`. */
  today: string
  /** Phones: render nothing while there is no bill this period (fewer empty cards). */
  hideEmptyOnMobile?: boolean
}>()
const { t } = useI18n()
const toast = useToast()

const list = useRecurring(() => props.gid)
const bills = computed(() =>
  billsFor(list.data.value ?? [], props.today, props.range.from, props.range.to),
)
const unpaid = computed(() => bills.value.filter((b) => b.status !== 'paid'))
const unpaidTotal = computed(() => unpaid.value.reduce((s, b) => s + b.item.amount, 0))
const overdue = computed(() => unpaid.value.filter((b) => b.status === 'overdue').length)
const paidCount = computed(() => bills.value.length - unpaid.value.length)
const hasAny = computed(() => (list.data.value ?? []).some((r) => r.kind === 'expense'))

function when(b: Bill) {
  if (b.status === 'paid')
    return t('bills.paidOn', { date: formatShortDate(b.item.last_recorded_on!) })
  if (b.days < 0) return t('bills.overdue', { n: -b.days }, -b.days)
  if (b.days === 0) return t('bills.today')
  if (b.days === 1) return t('bills.tomorrow')
  return t('bills.dueOn', { date: formatShortDate(b.item.next_on).replace(/ \d{4}$/, '') })
}
function plan(b: Bill) {
  const r = b.item
  if (r.installments == null) return null
  const k = b.status === 'paid' ? r.installments_paid : r.installments_paid + 1
  return t('bills.installment', { k, n: r.installments })
}

const record = useRecordRecurring(() => props.gid)
const payingId = ref<number | null>(null)
async function pay(b: Bill) {
  payingId.value = b.item.id
  try {
    const res = await record.mutateAsync(b.item.id)
    toast.success(
      res.transaction
        ? t('bills.paidToast', { name: b.item.note })
        : t('recurring.alreadyRecorded'),
    )
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  } finally {
    payingId.value = null
  }
}
</script>

<template>
  <GlassCard
    as="section"
    aria-labelledby="bills-title"
    data-test="bills-card"
    :class="hideEmptyOnMobile && !list.isPending.value && bills.length === 0 && 'max-md:hidden'"
  >
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <h2 id="bills-title" class="text-lg text-fg">{{ t('bills.title') }}</h2>
        <Skeleton v-if="list.isPending.value" class="mt-2 h-5 w-48" />
        <p v-else-if="bills.length" class="mt-1 text-sm text-fg-muted" data-test="bills-summary">
          <template v-if="unpaid.length">
            {{ t('bills.unpaid', { amount: formatRupiah(unpaidTotal) }) }}
            <span v-if="overdue" class="font-semibold text-expense">
              · {{ t('bills.overdueCount', { n: overdue }, overdue) }}
            </span>
          </template>
          <template v-else>{{ t('bills.allPaid') }}</template>
          <span v-if="paidCount"> · {{ t('bills.paidCount', { n: paidCount }, paidCount) }}</span>
        </p>
      </div>
      <RouterLink
        :to="{ name: 'recurring' }"
        class="grid size-11 shrink-0 place-items-center rounded-control bg-fg text-on-accent transition-[filter,scale] hover:brightness-95 active:scale-[0.97]"
        :aria-label="t('bills.manage')"
      >
        <ArrowRight :size="18" :stroke-width="1.75" />
      </RouterLink>
    </div>

    <div v-if="list.isPending.value" class="mt-4 flex flex-col gap-2">
      <Skeleton v-for="i in 2" :key="i" rounded="inner" class="h-16" />
    </div>
    <div
      v-else-if="!bills.length"
      class="mt-4 flex items-center gap-3 rounded-inner bg-glass px-4 py-4 text-sm text-fg-muted"
    >
      <ReceiptText :size="20" :stroke-width="1.75" class="shrink-0" aria-hidden="true" />
      <p class="min-w-0 flex-1">{{ hasAny ? t('bills.noneThisPeriod') : t('bills.empty') }}</p>
      <RouterLink
        v-if="!hasAny"
        :to="{ name: 'recurring' }"
        class="shrink-0 font-semibold text-accent hover:underline"
        >{{ t('bills.add') }}</RouterLink
      >
    </div>
    <ul v-else class="mt-4 flex flex-col gap-2">
      <li
        v-for="b in bills"
        :key="b.item.id"
        data-test="bill-row"
        :class="[
          'flex min-w-0 items-start gap-3 rounded-inner px-3 py-2.5',
          b.status === 'overdue' ? 'bg-expense/10 ring-1 ring-expense/30' : 'bg-glass',
          b.status === 'paid' && 'opacity-60',
        ]"
      >
        <span
          class="mt-0.5 grid size-10 shrink-0 place-items-center rounded-control bg-glass-strong text-lg"
          aria-hidden="true"
          >{{ b.item.category?.icon ?? '🧾' }}</span
        >
        <div class="min-w-0 flex-1">
          <div class="flex min-w-0 items-baseline gap-2">
            <p class="min-w-0 flex-1 truncate text-sm font-semibold text-fg">{{ b.item.note }}</p>
            <span class="shrink-0 text-sm font-semibold text-fg tabular-nums">{{
              formatRupiah(b.item.amount)
            }}</span>
          </div>
          <div class="mt-1 flex min-w-0 items-center gap-2">
            <p class="min-w-0 flex-1 text-xs">
              <span
                :class="
                  b.status === 'overdue'
                    ? 'font-semibold text-expense'
                    : b.status === 'due'
                      ? 'font-semibold text-warn'
                      : 'text-fg-subtle'
                "
                >{{ when(b) }}</span
              >
              <span v-if="plan(b)" class="text-fg-subtle"> · {{ plan(b) }}</span>
            </p>
            <span
              v-if="b.status === 'paid'"
              class="grid size-6 shrink-0 place-items-center rounded-full bg-income/15 text-income"
              data-test="bill-paid"
            >
              <Check :size="14" :stroke-width="2.25" aria-hidden="true" />
              <span class="sr-only">{{ t('bills.paid') }}</span>
            </span>
            <span v-else-if="b.item.auto_record" class="shrink-0 text-xs text-fg-subtle">{{
              t('bills.auto')
            }}</span>
            <AppButton
              v-else
              size="sm"
              class="shrink-0"
              :variant="b.status === 'overdue' || b.status === 'due' ? 'primary' : 'ghost'"
              data-test="bill-pay"
              :loading="payingId === b.item.id"
              :aria-label="t('bills.payAria', { name: b.item.note })"
              @click="pay(b)"
            >
              {{ t('bills.pay') }}
            </AppButton>
          </div>
        </div>
      </li>
    </ul>
  </GlassCard>
</template>
