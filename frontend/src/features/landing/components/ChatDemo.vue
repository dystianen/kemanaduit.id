<script setup lang="ts">
import { SendHorizontal } from 'lucide-vue-next'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Locale } from '@/shared/i18n'
import AppLogo from '@/shared/ui/AppLogo.vue'
import { demoTurns } from '../demo'

/*
 * The hero: a Telegram-style chat that plays itself. A message is typed into the input,
 * sent, and the bot answers in its real reply format; then the next one. It pauses while
 * off screen or in a background tab, and shows the finished chat when motion is reduced.
 */
const { t, locale } = useI18n()
const turns = computed(() => demoTurns[locale.value as Locale] ?? demoTurns.id)

/** How many turns have been sent, whether the newest one has its reply, and the input text. */
const sent = ref(0)
const replied = ref(0)
const typingBot = ref(false)
const draft = ref('')

const root = ref<HTMLElement | null>(null)
let onScreen = true
let run = 0

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))
/** Waits `ms`, plus however long the demo is off screen or the tab is hidden. */
async function wait(ms: number, id: number) {
  await sleep(ms)
  while (id === run && (!onScreen || document.hidden)) await sleep(250)
  return id === run
}

function showAll() {
  sent.value = turns.value.length
  replied.value = turns.value.length
  typingBot.value = false
  draft.value = ''
}

async function play() {
  const id = ++run
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return showAll()
  for (;;) {
    sent.value = 0
    replied.value = 0
    draft.value = ''
    if (!(await wait(700, id))) return
    for (const [i, turn] of turns.value.entries()) {
      for (const ch of turn.message) {
        draft.value += ch
        if (!(await wait(55, id))) return
      }
      if (!(await wait(250, id))) return
      draft.value = ''
      sent.value = i + 1
      typingBot.value = true
      if (!(await wait(750, id))) return
      typingBot.value = false
      replied.value = i + 1
      if (!(await wait(1500, id))) return
    }
    if (!(await wait(3500, id))) return
  }
}

let observer: IntersectionObserver | null = null
onMounted(() => {
  if (root.value && 'IntersectionObserver' in window) {
    observer = new IntersectionObserver(([e]) => (onScreen = e?.isIntersecting ?? true))
    observer.observe(root.value)
  }
  void play()
})
onBeforeUnmount(() => {
  run++
  observer?.disconnect()
})
// A language switch restarts the conversation in the new language.
watch(locale, () => void play())
</script>

<template>
  <figure
    ref="root"
    class="chat glass-strong flex w-full max-w-[400px] flex-col overflow-hidden rounded-card"
    :aria-label="t('landing.demo.label')"
  >
    <header class="flex items-center gap-3 border-b border-glass-border px-5 py-4">
      <AppLogo :size="40" />
      <div class="min-w-0">
        <p class="font-display text-[15px] text-fg">Kemanaduit.id</p>
        <p class="text-xs text-fg-subtle" aria-hidden="true">
          {{ typingBot ? t('landing.demo.typing') : 'bot' }}
        </p>
      </div>
    </header>

    <!-- Decorative replay; the same content is described in text on the page. -->
    <div class="log flex flex-col justify-end gap-3 px-4 py-5" aria-hidden="true">
      <template v-for="(turn, i) in turns" :key="`${locale}-${i}`">
        <p
          v-if="i < sent"
          class="bubble-in self-end rounded-[20px] rounded-br-md bg-accent px-4 py-2.5 text-[15px] font-medium text-on-accent"
        >
          {{ turn.message }}
        </p>
        <div
          v-if="i < replied"
          class="bubble-in glass max-w-[88%] self-start rounded-[20px] rounded-bl-md px-4 py-3 text-[14px] leading-snug text-fg"
        >
          <p>{{ turn.header }}</p>
          <p class="mt-2">{{ turn.icon }} {{ turn.title }}</p>
          <p class="amount font-display text-[22px] text-fg">{{ turn.amount }}</p>
          <p class="text-fg-muted">{{ turn.detail }}</p>
          <p class="mt-2 text-fg-muted">{{ turn.total }}</p>
          <p class="text-fg-muted">{{ turn.code }}</p>
          <p class="mt-2">{{ turn.reward }}</p>
        </div>
        <!-- The bot's action buttons, shown under the newest reply only to save room. -->
        <div
          v-if="i + 1 === replied && !typingBot"
          class="bubble-in -mt-1.5 grid max-w-[88%] grid-cols-2 gap-1.5 self-start text-[13px] font-semibold"
        >
          <span class="action">{{ t('landing.demo.changeCategory') }}</span>
          <span class="action">{{ t('landing.demo.changeWallet') }}</span>
          <span class="action col-span-2">{{ t('landing.demo.delete') }}</span>
        </div>
      </template>
      <p
        v-if="typingBot"
        class="glass flex w-fit gap-1 self-start rounded-[20px] rounded-bl-md px-4 py-3.5"
      >
        <span class="dot" /><span class="dot" /><span class="dot" />
      </p>
    </div>

    <div class="flex items-center gap-2 border-t border-glass-border p-3" aria-hidden="true">
      <p
        class="flex h-11 min-w-0 flex-1 items-center rounded-full bg-glass px-4 text-[15px]"
        :class="draft ? 'text-fg' : 'text-fg-subtle'"
      >
        <span class="truncate">{{ draft || t('landing.demo.placeholder') }}</span>
        <span v-if="draft" class="caret" />
      </p>
      <span
        class="grid size-11 shrink-0 place-items-center rounded-full transition-colors"
        :class="draft ? 'bg-accent text-on-accent' : 'bg-glass text-fg-subtle'"
      >
        <SendHorizontal :size="18" />
      </span>
    </div>
  </figure>
</template>

<style scoped>
/* Fixed height so the page never jumps while the chat grows; old messages scroll off the top. */
.log {
  height: 500px;
  overflow: hidden;
  mask-image: linear-gradient(to bottom, transparent, black 56px);
}

.amount {
  font-variant-numeric: tabular-nums;
}

.action {
  display: block;
  overflow: hidden;
  padding: 0.5rem 0.75rem;
  border-radius: 12px;
  background: var(--color-glass);
  color: var(--color-fg);
  text-align: center;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.bubble-in {
  animation: bubble-in var(--duration-base) var(--ease-out) backwards;
  transform-origin: bottom;
}

@keyframes bubble-in {
  from {
    opacity: 0;
    transform: translateY(8px) scale(0.97);
  }
}

.dot {
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: var(--color-fg-muted);
  animation: dot 1s ease-in-out infinite;
}
.dot:nth-child(2) {
  animation-delay: 0.15s;
}
.dot:nth-child(3) {
  animation-delay: 0.3s;
}

@keyframes dot {
  0%,
  60%,
  100% {
    opacity: 0.35;
    transform: translateY(0);
  }
  30% {
    opacity: 1;
    transform: translateY(-3px);
  }
}

.caret {
  width: 2px;
  height: 1.1em;
  margin-left: 2px;
  background: var(--color-accent);
}

@media (max-width: 480px) {
  .log {
    height: 440px;
  }
}
</style>
