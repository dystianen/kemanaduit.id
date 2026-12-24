<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Pencil, Trash2 } from 'lucide-vue-next'
import { computed } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import type { Tx } from '@/shared/api/types'
import { formatDate, formatRupiah } from '@/shared/lib/format'

const props = withDefaults(defineProps<{ items: Tx[]; compact?: boolean }>(), { compact: false })
const emit = defineEmits<{ edit: [tx: Tx]; delete: [tx: Tx] }>()

const session = useSessionStore()
const { t } = useI18n()
const showAuthor = computed(() => session.activeGroup != null && !session.activeGroup.is_personal)

/** Consecutive rows sharing `occurred_on` (the API already sorts newest first). */
const groups = computed(() => {
  const out: { date: string; items: Tx[] }[] = []
  for (const tx of props.items) {
    const last = out[out.length - 1]
    if (last && last.date === tx.occurred_on) last.items.push(tx)
    else out.push({ date: tx.occurred_on, items: [tx] })
  }
  return out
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
          v-for="tx in g.items"
          :key="tx.id"
          data-test="tx-row"
          class="hover-glow flex min-w-0 items-center gap-3 rounded-inner border border-glass-border bg-glass px-3 py-3 hover:bg-glass-strong md:px-4"
        >
          <span
            class="grid size-11 shrink-0 place-items-center rounded-control bg-glass-strong text-xl"
            :style="tint(tx)"
            aria-hidden="true"
          >
            {{ tx.category?.icon ?? '•' }}
          </span>
          <div class="min-w-0 flex-1">
            <p class="truncate text-[15px] font-semibold text-fg">{{ label(tx) }}</p>
            <p class="truncate text-[13px] text-fg-muted">
              {{ tx.category?.name ?? t('common.noCategory') }} · {{ tx.wallet.name }}
              <template v-if="showAuthor">
                · {{ t('transactions.list.by', { name: tx.created_by.display_name }) }}</template
              >
            </p>
          </div>
          <div
            :class="[
              'flex shrink-0',
              compact ? 'items-center' : 'flex-col items-end md:flex-row md:items-center md:gap-1',
            ]"
          >
            <span
              data-test="tx-amount"
              :class="[
                'shrink-0 font-display text-[15px] font-semibold tabular-nums md:text-base',
                tx.kind === 'income' ? 'text-income' : 'text-expense',
              ]"
            >
              {{ amount(tx) }}
            </span>
            <div v-if="!compact" class="-mr-2 -mb-2 flex items-center md:mb-0">
              <button
                type="button"
                class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
                :aria-label="actionLabel('editAria', tx)"
                @click="emit('edit', tx)"
              >
                <Pencil :size="18" :stroke-width="1.75" />
              </button>
              <button
                type="button"
                class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-expense"
                :aria-label="actionLabel('deleteAria', tx)"
                @click="emit('delete', tx)"
              >
                <Trash2 :size="18" :stroke-width="1.75" />
              </button>
            </div>
          </div>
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
