<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'

/*
 * The feature tour as sticky stacking cards: each card pins near the top of the screen and
 * the next one slides up over it, while the cards underneath shrink back and dim. The
 * shrinking follows the scroll position exactly (no timed fade). With reduced motion the
 * cards still pin and stack, they just don't scale.
 */
const { t } = useI18n()

const cards = [
  { key: 'summary', h: 1385, accent: 'var(--color-cat-1)' },
  { key: 'goals', h: 992, accent: 'var(--color-cat-2)' },
  { key: 'transactions', h: 1385, accent: 'var(--color-cat-3)' },
  { key: 'debts', h: 900, accent: 'var(--color-cat-4)' },
] as const

const items = ref<HTMLElement[]>([])
const inners = ref<HTMLElement[]>([])

let frame = 0
function update() {
  frame = 0
  const list = items.value
  const vh = window.innerHeight
  for (let i = 0; i < list.length; i++) {
    const inner = inners.value[i]
    if (!inner) continue
    // How far the cards above this one have covered it: 0 = untouched, up to 1 per card.
    let covered = 0
    const pinTop = list[i]!.getBoundingClientRect().top
    for (let j = i + 1; j < list.length; j++) {
      const top = list[j]!.getBoundingClientRect().top
      const p = (vh - top) / Math.max(1, vh - pinTop)
      covered += Math.min(1, Math.max(0, p))
    }
    const scale = 1 - Math.min(covered, 3) * 0.05
    inner.style.transform = `scale(${scale})`
    inner.style.filter = covered > 0 ? `brightness(${1 - Math.min(covered, 2) * 0.28})` : ''
  }
}
function onScroll() {
  if (!frame) frame = requestAnimationFrame(update)
}

let motion: MediaQueryList | null = null
onMounted(() => {
  motion = window.matchMedia('(prefers-reduced-motion: reduce)')
  if (motion.matches) return
  window.addEventListener('scroll', onScroll, { passive: true })
  window.addEventListener('resize', onScroll)
  update()
})
onBeforeUnmount(() => {
  window.removeEventListener('scroll', onScroll)
  window.removeEventListener('resize', onScroll)
  if (frame) cancelAnimationFrame(frame)
})
</script>

<template>
  <div class="stack">
    <article
      v-for="(c, i) in cards"
      :key="c.key"
      ref="items"
      class="card"
      :style="{ '--i': i, '--accent': c.accent }"
    >
      <div ref="inners" class="inner glass-strong">
        <div class="copy">
          <h3 class="title font-display">{{ t(`landing.tour.${c.key}.title`) }}</h3>
          <p class="body text-fg-muted">{{ t(`landing.tour.${c.key}.body`) }}</p>
          <p class="cmd">{{ t(`landing.tour.${c.key}.bot`) }}</p>
        </div>
        <div class="visual">
          <img
            :src="`/landing/${c.key}.webp`"
            width="1800"
            :height="c.h"
            loading="lazy"
            decoding="async"
            :alt="t(`landing.tour.${c.key}.alt`)"
          />
        </div>
      </div>
    </article>
  </div>
</template>

<style scoped>
.stack {
  --pin: 88px;
  --peek: 22px;
  display: flex;
  flex-direction: column;
  /* Scroll room between cards: how long each one stays on top before the next arrives. */
  gap: 34vh;
  padding-bottom: 6vh;
}

.card {
  position: sticky;
  top: calc(var(--pin) + var(--i) * var(--peek));
}

.inner {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  min-height: min(580px, calc(100svh - var(--pin) - 4 * var(--peek) - 24px));
  overflow: hidden;
  border-radius: var(--radius-card);
  background:
    radial-gradient(
      120% 90% at 100% 100%,
      color-mix(in srgb, var(--accent) 22%, transparent),
      transparent 60%
    ),
    var(--color-surface-raised);
  transform-origin: 50% 0;
  will-change: transform;
}

.copy {
  display: flex;
  flex-direction: column;
  justify-content: center;
  padding: 3.5rem 3rem;
}
.title {
  font-size: clamp(1.7rem, 3vw, 2.5rem);
  line-height: 1.08;
  letter-spacing: -0.025em;
  text-wrap: balance;
}
.body {
  margin-top: 1.1rem;
  font-size: 1.125rem;
  line-height: 1.65;
}
.cmd {
  width: fit-content;
  margin-top: 1.6rem;
  padding: 0.45rem 0.9rem;
  border-radius: 999px;
  background: var(--accent);
  color: var(--color-on-accent);
  font-size: 15px;
  font-weight: 600;
}

/* The screenshot sits on the card's lit corner and runs off its right and bottom edges. */
.visual {
  position: relative;
  padding: 3rem 0 0 0.5rem;
}
.visual img {
  display: block;
  width: 118%;
  max-width: none;
  height: auto;
  border: 1px solid var(--color-glass-border);
  border-radius: var(--radius-inner);
  box-shadow:
    0 0 0 6px color-mix(in srgb, var(--accent) 14%, transparent),
    0 30px 80px rgb(0 0 0 / 0.55);
}

@media (max-width: 899px) {
  .stack {
    --pin: 72px;
    --peek: 14px;
    gap: 22vh;
  }
  .inner {
    grid-template-columns: minmax(0, 1fr);
    min-height: 0;
  }
  .copy {
    padding: 1.75rem 1.5rem 0.5rem;
  }
  .title {
    font-size: 1.5rem;
  }
  .body {
    margin-top: 0.6rem;
    font-size: 1rem;
    line-height: 1.55;
  }
  .cmd {
    margin-top: 1rem;
    font-size: 14px;
  }
  .visual {
    padding: 1.25rem 0 0 1.5rem;
  }
  .visual img {
    width: 135%;
  }
}

@media (prefers-reduced-motion: reduce) {
  .inner {
    transform: none !important;
    filter: none !important;
  }
}
</style>
