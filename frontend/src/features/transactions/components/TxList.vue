<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ArrowRight, Pencil, Trash2 } from 'lucide-vue-next'
import { computed } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import type { Transfer, Tx } from '@/shared/api/types'
import { formatDate, formatRupiah } from '@/shared/lib/format'

const props = withDefaults(
  defineProps<{
    items: Tx[]
    /** Transfers shown between the transactions of the same day. */
    transfers?: Transfer[]
    compact?: boolean
  }>(),
  { transfers: () => [], compact: false },
)
const emit = defineEmits<{
  edit: [tx: Tx]
  delete: [tx: Tx]
  editTransfer: [tr: Transfer]
  deleteTransfer: [tr: Transfer]
}>()

type Entry = { key: string; tx: Tx; tr?: undefined } | { key: string; tr: Transfer; tx?: undefined }

const session = useSessionStore()
const { t } = useI18n()
const showAuthor = computed(() => session.activeGroup != null && !session.activeGroup.is_personal)

/** Rows per day, newest first; transfers are merged in by date and creation time. */
const groups = computed(() => {
  const entries: (Entry & { date: string; at: string })[] = [
    ...props.items.map((tx) => ({ key: `t${tx.id}`, tx, date: tx.occurred_on, at: tx.created_at })),
    ...props.transfers.map((tr) => ({
      key: `x${tr.id}`,
      tr,
      date: tr.occurred_on,
      at: tr.created_at,
    })),
  ]
  if (props.transfers.length) {
    entries.sort((a, b) =>
      a.date === b.date ? b.at.localeCompare(a.at) : b.date.localeCompare(a.date),
    )
  }
  const out: { date: string; items: Entry[] }[] = []
  for (const e of entries) {
    const last = out[out.length - 1]
    if (last && last.date === e.date) last.items.push(e)
    else out.push({ date: e.date, items: [e] })
  }
  return out
})
const transferAria = (action: 'editAria' | 'deleteAria', tr: Transfer) =>
  t(`transactions.list.transfer.${action}`, {
    from: tr.from_wallet.name,
    to: tr.to_wallet.name,
    amount: formatRupiah(tr.amount),
    date: formatDate(tr.occurred_on),
  })

const label = (tx: Tx) => tx.note || tx.category?.name || t('transactions.list.fallback')
/** Accessible name for row actions: note, amount and date identify the row. */
const actionLabel = (action: 'editAria' | 'deleteAria', tx: Tx) =>
  t(`transactions.list.${action}`, {
    label: label(tx),
    amount: formatRupiah(tx.amount),
    date: formatDate(tx.occurred_on),
  })
const amount = (tx: Tx) => `${tx.kind === 'income' ? '+' : '−'}${formatRupiah(tx.amount)}`
/** Category colour tints the icon tile; it is user data, not a design token. */
const tint = (tx: Tx) =>
  tx.category
    ? { backgroundColor: `color-mix(in srgb, ${tx.category.color} 22%, transparent)` }
    : {}

/**
 * A leaving row/day is pinned in place and taken out of the flow, so the rest slides up with
 * the move transition (transform only) while it fades out.
 */
function pin(el: Element) {
  const node = el as HTMLElement
  node.style.width = `${node.offsetWidth}px`
  node.style.top = `${node.offsetTop}px`
  node.style.left = `${node.offsetLeft}px`
  node.style.position = 'absolute'
}
</script>

<template>
  <TransitionGroup tag="div" name="tx" class="relative flex flex-col gap-5" @before-leave="pin">
    <section v-for="g in groups" :key="g.date" class="flex flex-col gap-2">
      <h3
        data-test="tx-date"
        class="px-1 font-sans text-xs font-semibold tracking-wide text-fg-subtle uppercase"
      >
        {{ formatDate(g.date) }}
      </h3>
      <TransitionGroup tag="ul" name="tx" class="relative flex flex-col gap-2" @before-leave="pin">
        <li
          v-for="e in g.items"
          :key="e.key"
          :data-test="e.tr ? 'tx-transfer-row' : 'tx-row'"
          :class="[
            'hover-glow flex min-w-0 items-center gap-3 rounded-inner border border-glass-border px-3 py-3 hover:bg-glass-strong md:px-4',
            e.tr ? 'border-dashed bg-glass/60' : 'bg-glass',
          ]"
        >
          <template v-if="e.tr">
            <span
              class="grid size-11 shrink-0 place-items-center rounded-control bg-glass-strong text-lg text-fg-muted"
              aria-hidden="true"
              >⇄</span
            >
            <div class="min-w-0 flex-1">
              <p class="truncate text-[15px] font-semibold text-fg">
                {{ e.tr.note || t('transactions.list.transfer.title') }}
              </p>
              <p class="flex min-w-0 items-center gap-1 text-[13px] text-fg-muted">
                <span class="truncate">{{ e.tr.from_wallet.name }}</span>
                <ArrowRight :size="13" :stroke-width="2" class="shrink-0" aria-hidden="true" />
                <span class="truncate">{{ e.tr.to_wallet.name }}</span>
                <span v-if="e.tr.fee" class="shrink-0"
                  >·
                  {{
                    t('transactions.list.transfer.fee', { amount: formatRupiah(e.tr.fee) })
                  }}</span
                >
              </p>
            </div>
            <div
              :class="[
                'flex shrink-0',
                compact
                  ? 'items-center'
                  : 'flex-col items-end md:flex-row md:items-center md:gap-1',
              ]"
            >
              <span
                class="shrink-0 font-display text-[15px] font-semibold text-fg-muted tabular-nums md:text-base"
              >
                {{ formatRupiah(e.tr.amount) }}
              </span>
              <div v-if="!compact" class="-mr-2 -mb-2 flex items-center md:mb-0">
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="transferAria('editAria', e.tr)"
                  @click="emit('editTransfer', e.tr)"
                >
                  <Pencil :size="18" :stroke-width="1.75" />
                </button>
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-expense"
                  :aria-label="transferAria('deleteAria', e.tr)"
                  @click="emit('deleteTransfer', e.tr)"
                >
                  <Trash2 :size="18" :stroke-width="1.75" />
                </button>
              </div>
            </div>
          </template>
          <template v-else-if="e.tx">
            <span
              class="grid size-11 shrink-0 place-items-center rounded-control bg-glass-strong text-xl"
              :style="tint(e.tx)"
              aria-hidden="true"
            >
              {{ e.tx.category?.icon ?? '•' }}
            </span>
            <div class="min-w-0 flex-1">
              <p class="truncate text-[15px] font-semibold text-fg">{{ label(e.tx) }}</p>
              <p class="truncate text-[13px] text-fg-muted">
                {{ e.tx.category?.name ?? t('common.noCategory') }} · {{ e.tx.wallet.name }}
                <template v-if="showAuthor">
                  ·
                  {{ t('transactions.list.by', { name: e.tx.created_by.display_name }) }}</template
                >
              </p>
            </div>
            <div
              :class="[
                'flex shrink-0',
                compact
                  ? 'items-center'
                  : 'flex-col items-end md:flex-row md:items-center md:gap-1',
              ]"
            >
              <span
                data-test="tx-amount"
                :class="[
                  'shrink-0 font-display text-[15px] font-semibold tabular-nums md:text-base',
                  e.tx.kind === 'income' ? 'text-income' : 'text-expense',
                ]"
              >
                {{ amount(e.tx) }}
              </span>
              <div v-if="!compact" class="-mr-2 -mb-2 flex items-center md:mb-0">
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                  :aria-label="actionLabel('editAria', e.tx)"
                  @click="emit('edit', e.tx)"
                >
                  <Pencil :size="18" :stroke-width="1.75" />
                </button>
                <button
                  type="button"
                  class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-expense"
                  :aria-label="actionLabel('deleteAria', e.tx)"
                  @click="emit('delete', e.tx)"
                >
                  <Trash2 :size="18" :stroke-width="1.75" />
                </button>
              </div>
            </div>
          </template>
        </li>
      </TransitionGroup>
    </section>
  </TransitionGroup>
</template>

<style scoped>
.tx-move,
.tx-enter-active {
  transition:
    transform var(--duration-slow) var(--ease-out),
    opacity var(--duration-base) var(--ease-out);
}
.tx-leave-active {
  transition:
    transform var(--duration-base) var(--ease-out),
    opacity var(--duration-fast) var(--ease-out);
}
.tx-enter-from {
  opacity: 0;
  transform: translateY(-8px);
}
.tx-leave-to {
  opacity: 0;
  transform: translateX(24px);
}
</style>
