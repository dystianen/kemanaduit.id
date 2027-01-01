<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'

/*
 * The feature tour as one scroll-driven story: a phone stays pinned in the middle of the
 * screen and its screen changes to the next real screenshot as you scroll, while the caption
 * and the progress rail follow. The section is as tall as its steps (STEP_VH each); the
 * sticky stage inside it is one screen high. Every caption is in the markup (search engines,
 * screen readers); only the active one is shown.
 */
const { t } = useI18n()

const steps = [
  { key: 'quick', cmd: 'kopi susu 18rb', color: 'var(--color-cat-1)' },
  { key: 'wallets', cmd: '/saldo', color: 'var(--color-cat-2)' },
  { key: 'transfer', cmd: '/transfer', color: 'var(--color-cat-3)' },
  { key: 'recurring', cmd: '/rutin', color: 'var(--color-cat-4)' },
  { key: 'budget', cmd: '/bolehbeli', color: 'var(--color-cat-5)' },
  { key: 'goals', cmd: '/nabung', color: 'var(--color-cat-6)' },
  { key: 'debts', cmd: '/patungan', color: 'var(--color-cat-7)' },
  { key: 'summary', cmd: '/insight', color: 'var(--color-cat-2)' },
  { key: 'family', cmd: '#keluarga', color: 'var(--color-cat-1)' },
  { key: 'privacy', cmd: '', color: 'var(--color-cat-3)' },
] as const
/** Scroll distance per step, in viewport heights. */
const STEP_VH = 70

const root = ref<HTMLElement | null>(null)
/** 0..1 across the whole section. */
const progress = ref(0)
const active = computed(() => Math.min(steps.length - 1, Math.floor(progress.value * steps.length)))

let frame = 0
function measure() {
  frame = 0
  const el = root.value
  if (!el) return
  const r = el.getBoundingClientRect()
  const room = r.height - window.innerHeight
  progress.value = room > 0 ? Math.min(0.9999, Math.max(0, -r.top / room)) : 0
}
function onScroll() {
  if (!frame) frame = requestAnimationFrame(measure)
}

/** Rail buttons: scroll to the middle of that step's stretch. */
function goTo(i: number) {
  const el = root.value
  if (!el) return
  const room = el.offsetHeight - window.innerHeight
  const top = el.getBoundingClientRect().top + window.scrollY
  const smooth = !window.matchMedia('(prefers-reduced-motion: reduce)').matches
  window.scrollTo({
    top: top + room * ((i + 0.5) / steps.length),
    behavior: smooth ? 'smooth' : 'auto',
  })
}

onMounted(() => {
  window.addEventListener('scroll', onScroll, { passive: true })
  window.addEventListener('resize', onScroll)
  measure()
})
onBeforeUnmount(() => {
  window.removeEventListener('scroll', onScroll)
  window.removeEventListener('resize', onScroll)
  if (frame) cancelAnimationFrame(frame)
})

function state(i: number) {
  return i === active.value ? 'is-active' : i < active.value ? 'is-past' : 'is-next'
}
const pad = (n: number) => String(n).padStart(2, '0')
</script>

<template>
  <div
    ref="root"
    class="flow"
    :style="{ '--steps': steps.length, '--step-vh': `${STEP_VH}vh`, '--glow': steps[active].color }"
  >
    <div class="stage">
      <div class="copy">
        <p class="counter font-display" aria-hidden="true">
          <span class="text-fg">{{ pad(active + 1) }}</span>
          <span class="text-fg-subtle"> / {{ pad(steps.length) }}</span>
        </p>

        <!-- Progress: segments on phones, a labelled rail on wide screens. -->
        <div class="segments" aria-hidden="true">
          <span v-for="(s, i) in steps" :key="s.key" class="segment" :class="{ on: i <= active }" />
        </div>

        <ol class="captions">
          <li
            v-for="(s, i) in steps"
            :key="s.key"
            class="caption"
            :class="state(i)"
            :aria-current="i === active ? 'step' : undefined"
          >
            <h3 class="title font-display">{{ t(`landing.flow.steps.${s.key}.title`) }}</h3>
            <p class="body text-fg-muted">{{ t(`landing.flow.steps.${s.key}.body`) }}</p>
            <p v-if="s.cmd" class="cmd" :style="{ '--c': s.color }">{{ s.cmd }}</p>
          </li>
        </ol>

        <nav class="rail" :aria-label="t('landing.flow.title')">
          <button
            v-for="(s, i) in steps"
            :key="s.key"
            type="button"
            class="rail-item"
            :class="{ on: i === active, done: i < active }"
            @click="goTo(i)"
          >
            <span class="dot" :style="{ '--c': s.color }" />
            {{ t(`landing.flow.steps.${s.key}.short`) }}
          </button>
        </nav>
      </div>

      <div class="device-wrap">
        <div class="glow" aria-hidden="true" />
        <div class="device">
          <div class="screen">
            <img
              v-for="(s, i) in steps"
              :key="s.key"
              :src="`/landing/flow/${s.key}.webp`"
              width="720"
              height="1558"
              :loading="i < 2 ? 'eager' : 'lazy'"
              decoding="async"
              :alt="t(`landing.flow.steps.${s.key}.title`)"
              class="shot"
              :class="state(i)"
            />
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.flow {
  position: relative;
  height: calc(var(--steps) * var(--step-vh) + 100svh);
}

.stage {
  position: sticky;
  top: 0;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 4rem;
  height: 100svh;
  padding-block: 5rem 3rem;
}

/* ---- Caption side ---- */
.copy {
  position: relative;
  max-width: 30rem;
}
.counter {
  font-size: 1rem;
  letter-spacing: 0.04em;
}
.segments {
  display: none;
}
.captions {
  position: relative;
  display: grid;
  margin-top: 1.25rem;
}
/* All captions share one grid cell; only the active one is visible. */
.caption {
  grid-area: 1 / 1;
  transition:
    opacity 450ms var(--ease-out),
    transform 600ms var(--ease-out);
}
.caption.is-past {
  opacity: 0;
  transform: translateY(-28px);
  pointer-events: none;
}
.caption.is-next {
  opacity: 0;
  transform: translateY(28px);
  pointer-events: none;
}
.title {
  font-size: clamp(2rem, 3.6vw, 3rem);
  line-height: 1.05;
  letter-spacing: -0.03em;
  text-wrap: balance;
}
.body {
  margin-top: 1rem;
  font-size: 1.15rem;
  line-height: 1.6;
  text-wrap: pretty;
}
.cmd {
  width: fit-content;
  margin-top: 1.4rem;
  padding: 0.45rem 0.95rem;
  border-radius: 18px 18px 6px 18px;
  background: var(--c);
  color: var(--color-on-accent);
  font-size: 15px;
  font-weight: 600;
}

.rail {
  display: grid;
  gap: 0.15rem;
  margin-top: 2.5rem;
  border-left: 1px solid var(--color-glass-border);
}
.rail-item {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-left: -5px;
  padding: 0.3rem 0.5rem 0.3rem 0;
  font-size: 0.9rem;
  color: var(--color-fg-subtle);
  text-align: left;
  transition: color 300ms;
}
.rail-item:hover,
.rail-item.done {
  color: var(--color-fg-muted);
}
.rail-item.on {
  color: var(--color-fg);
  font-weight: 600;
}
.dot {
  width: 9px;
  height: 9px;
  flex-shrink: 0;
  border-radius: 999px;
  background: var(--color-surface-raised);
  border: 1px solid var(--color-glass-border);
  transition:
    background 300ms,
    transform 300ms var(--ease-spring);
}
.rail-item.done .dot {
  background: var(--color-fg-subtle);
}
.rail-item.on .dot {
  background: var(--c);
  transform: scale(1.5);
  box-shadow: 0 0 14px var(--c);
}

/* ---- Phone side ---- */
.device-wrap {
  position: relative;
  display: grid;
  place-items: center;
}
.glow {
  position: absolute;
  inset: 10% -30%;
  border-radius: 50%;
  background: radial-gradient(
    closest-side,
    color-mix(in srgb, var(--glow) 34%, transparent),
    transparent
  );
  filter: blur(30px);
  transition: background 700ms var(--ease-out);
}
.device {
  --w: min(360px, calc((100svh - 8rem) * 0.4615));
  position: relative;
  width: var(--w);
  aspect-ratio: 720 / 1558;
  padding: 9px;
  border-radius: calc(var(--w) * 0.15);
  background: #0c0c0d;
  border: 1px solid rgb(255 255 255 / 0.14);
  box-shadow:
    0 0 0 2px #1b1b1d,
    0 40px 100px rgb(0 0 0 / 0.6);
}
.screen {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
  border-radius: calc(var(--w) * 0.13);
  background: #161617;
}
.shot {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: top;
  transition:
    opacity 500ms var(--ease-out),
    transform 700ms var(--ease-out);
}
.shot.is-active {
  opacity: 1;
  transform: none;
}
.shot.is-past {
  opacity: 0;
  transform: translateY(-6%) scale(0.96);
}
.shot.is-next {
  opacity: 0;
  transform: translateY(10%);
}

/* ---- Phones: caption on top, phone below, progress as segments ---- */
@media (max-width: 859px) {
  .flow {
    --step-vh: 60vh;
  }
  .stage {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
    align-items: start;
    gap: 1.25rem;
    padding-block: 4.25rem 1.25rem;
  }
  .copy {
    max-width: none;
  }
  .counter,
  .rail {
    display: none;
  }
  .segments {
    display: flex;
    gap: 4px;
  }
  .segment {
    height: 3px;
    flex: 1;
    border-radius: 2px;
    background: var(--color-glass-strong);
    transition: background 300ms;
  }
  .segment.on {
    background: var(--color-fg);
  }
  .captions {
    margin-top: 1rem;
  }
  .title {
    font-size: 1.6rem;
  }
  .body {
    margin-top: 0.5rem;
    font-size: 1rem;
    line-height: 1.5;
  }
  .cmd {
    margin-top: 0.75rem;
    font-size: 14px;
  }
  .device-wrap {
    height: 100%;
    min-height: 0;
  }
  .device {
    --w: min(300px, calc((100svh - 17rem) * 0.4615));
    padding: 7px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .caption,
  .shot,
  .glow,
  .dot {
    transition: none;
  }
}
</style>
