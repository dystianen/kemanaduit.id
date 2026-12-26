<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Bell, ChevronRight } from 'lucide-vue-next'
import { computed, nextTick, onBeforeUnmount, ref, useId, watch } from 'vue'
import { useRouter, type RouteLocationRaw } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import type { AppNotification } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { useMarkNotificationsRead, useNotifications } from '../api'

const session = useSessionStore()
const router = useRouter()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)
const feed = useNotifications(gid)
const markRead = useMarkNotificationsRead(gid)

const open = ref(false)
const root = ref<HTMLElement | null>(null)
const trigger = ref<HTMLButtonElement | null>(null)
const panel = ref<HTMLElement | null>(null)
const panelId = useId()

const items = computed(() => feed.data.value?.items ?? [])
const unread = computed(() => feed.data.value?.unread ?? 0)
/** What was new when the panel opened: keeps its "new" dot while the panel stays open. */
const freshKeys = ref<Set<string>>(new Set())

function when(days: number): string {
  if (days === 0) return t('notifications.when.today')
  if (days === 1) return t('notifications.when.tomorrow')
  return t('notifications.when.inDays', { n: days })
}

function title(n: AppNotification): string {
  switch (n.kind) {
    case 'budget_warn':
      return t('notifications.budgetWarn', {
        name: n.name,
        pct: n.limit ? Math.floor((n.amount * 100) / n.limit) : 0,
      })
    case 'budget_over':
      return t('notifications.budgetOver', { name: n.name })
    case 'debt':
      return n.direction === 'lent'
        ? t('notifications.debtLent', { name: n.name })
        : t('notifications.debtBorrowed', { name: n.name })
    case 'goal':
      return t('notifications.goal', { name: n.name })
    default:
      return n.name
  }
}

function detail(n: AppNotification): string {
  const amount = formatRupiah(n.amount)
  const days = n.days ?? 0
  switch (n.kind) {
    case 'budget_warn':
    case 'budget_over':
      return t('notifications.budgetDetail', { spent: amount, limit: formatRupiah(n.limit ?? 0) })
    case 'recurring':
      if (n.auto) return t('notifications.recurringAuto', { amount, when: when(days) })
      if (days < 0) return t('notifications.recurringLate', { amount, n: -days })
      return t(
        n.tx_kind === 'income' ? 'notifications.recurringIncome' : 'notifications.recurringDue',
        {
          amount,
          when: when(days),
        },
      )
    case 'debt':
      return days < 0
        ? t('notifications.debtLate', { amount, n: -days })
        : t('notifications.debtDue', { amount, when: when(days) })
    case 'goal':
      return t('notifications.goalDetail', { amount })
  }
  return ''
}

function target(n: AppNotification): RouteLocationRaw {
  switch (n.kind) {
    case 'recurring':
      return { name: 'recurring' }
    case 'debt':
      return { name: 'debts' }
    case 'goal':
      return { name: 'goals' }
    default:
      return { name: 'summary' }
  }
}

function links(): HTMLElement[] {
  return panel.value ? Array.from(panel.value.querySelectorAll<HTMLElement>('[data-item]')) : []
}

function close(returnFocus = false) {
  open.value = false
  if (returnFocus) trigger.value?.focus()
}

async function toggle() {
  if (open.value) return close()
  open.value = true
  freshKeys.value = new Set(items.value.filter((n) => !n.read).map((n) => n.key))
  void feed.refetch()
  // Opening the bell counts as seeing everything in it.
  if (freshKeys.value.size) markRead.mutate([...freshKeys.value])
  await nextTick()
  // Focus the panel, not the first entry: a mouse click shouldn't light up a focus ring.
  panel.value?.focus()
}

function go(n: AppNotification) {
  close()
  void router.push(target(n))
}

function onKey(e: KeyboardEvent) {
  const list = links()
  const i = list.indexOf(document.activeElement as HTMLElement)
  if (e.key === 'ArrowDown') list[(i + 1) % list.length]?.focus()
  else if (e.key === 'ArrowUp') list[(i <= 0 ? list.length : i) - 1]?.focus()
  else if (e.key === 'Escape') {
    e.stopPropagation()
    close(true)
  } else if (e.key === 'Tab') close()
  else return
  if (e.key !== 'Tab') e.preventDefault()
}

function onDocClick(e: MouseEvent) {
  if (root.value && !root.value.contains(e.target as Node)) close()
}

watch(open, (v) => {
  if (v) document.addEventListener('mousedown', onDocClick)
  else document.removeEventListener('mousedown', onDocClick)
})
onBeforeUnmount(() => document.removeEventListener('mousedown', onDocClick))
</script>

<template>
  <div ref="root" class="relative shrink-0">
    <button
      ref="trigger"
      type="button"
      data-test="bell"
      :class="[
        'relative grid size-11 place-items-center rounded-full transition-[background-color,scale] active:scale-[0.97]',
        open ? 'bg-fg text-on-accent' : 'glass text-fg hover:bg-glass-strong',
      ]"
      :aria-label="unread ? t('notifications.openUnread', { n: unread }) : t('notifications.open')"
      aria-haspopup="dialog"
      :aria-expanded="open"
      :aria-controls="panelId"
      @click="toggle"
    >
      <Bell :class="{ 'bell-ring': unread && !open }" :size="19" :stroke-width="1.75" />
      <span
        v-if="unread && !open"
        data-test="bell-badge"
        class="absolute -top-0.5 -right-0.5 grid h-5 min-w-5 place-items-center rounded-full bg-accent px-1 text-[11px] leading-none font-bold text-on-accent ring-2 ring-bg"
        aria-hidden="true"
        >{{ unread > 9 ? '9+' : unread }}</span
      >
    </button>

    <Transition
      enter-active-class="transition-[opacity,scale,translate] duration-(--duration-base) ease-out"
      leave-active-class="transition-[opacity,scale] duration-(--duration-fast) ease-out"
      enter-from-class="-translate-y-1 scale-[0.98] opacity-0"
      leave-to-class="scale-[0.98] opacity-0"
    >
      <div
        v-if="open"
        :id="panelId"
        ref="panel"
        role="dialog"
        tabindex="-1"
        :aria-label="t('notifications.title')"
        data-test="bell-panel"
        class="surface-raised fixed inset-x-4 top-[calc(max(1rem,env(safe-area-inset-top))+3.5rem)] z-40 origin-top rounded-inner p-1 outline-none md:absolute md:inset-x-auto md:top-full md:right-0 md:mt-2 md:w-[23rem] md:origin-top-right"
        @keydown="onKey"
      >
        <p class="px-4 pt-2.5 pb-1 text-sm font-semibold text-fg">{{ t('notifications.title') }}</p>

        <div v-if="!items.length" class="px-3 py-8 text-center" data-test="bell-empty">
          <p class="text-2xl" aria-hidden="true">🌿</p>
          <p class="mt-2 text-sm font-semibold text-fg">{{ t('notifications.emptyTitle') }}</p>
          <p class="mt-1 text-xs text-fg-subtle">{{ t('notifications.emptyDesc') }}</p>
        </div>

        <ul v-else class="max-h-[min(26rem,70vh)] overflow-y-auto overscroll-contain p-1">
          <li v-for="n in items" :key="n.key">
            <button
              type="button"
              data-item
              class="flex w-full items-start gap-3 rounded-control px-3 py-2.5 text-left transition-colors hover:bg-glass-strong focus-visible:bg-glass-strong"
              @click="go(n)"
            >
              <span
                :class="[
                  'grid size-9 shrink-0 place-items-center rounded-full text-base',
                  n.urgent ? 'bg-expense/15' : 'bg-glass-strong',
                ]"
                aria-hidden="true"
                >{{ n.icon }}</span
              >
              <span class="min-w-0 flex-1">
                <span class="flex items-center gap-2">
                  <span class="truncate text-sm font-semibold text-fg">{{ title(n) }}</span>
                  <span
                    v-if="freshKeys.has(n.key)"
                    class="size-2 shrink-0 rounded-full bg-accent"
                    data-test="bell-new"
                  />
                  <span v-if="freshKeys.has(n.key)" class="sr-only">{{
                    t('notifications.new')
                  }}</span>
                </span>
                <span
                  :class="['mt-0.5 block text-xs', n.urgent ? 'text-expense' : 'text-fg-subtle']"
                  >{{ detail(n) }}</span
                >
              </span>
              <ChevronRight
                class="mt-2 shrink-0 text-fg-subtle"
                :size="16"
                :stroke-width="1.75"
                aria-hidden="true"
              />
            </button>
          </li>
        </ul>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
/* A small swing when something new is waiting. */
.bell-ring {
  transform-origin: 50% 10%;
  animation: bell-ring 1.2s var(--ease-out) 0.4s 2;
}
@keyframes bell-ring {
  0%,
  60%,
  100% {
    rotate: 0deg;
  }
  10% {
    rotate: 14deg;
  }
  20% {
    rotate: -12deg;
  }
  30% {
    rotate: 8deg;
  }
  40% {
    rotate: -5deg;
  }
  50% {
    rotate: 2deg;
  }
}
@media (prefers-reduced-motion: reduce) {
  .bell-ring {
    animation: none;
  }
}
</style>
