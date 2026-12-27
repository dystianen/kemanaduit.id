<script setup lang="ts">
import {
  ArrowLeftRight,
  Bell,
  CalendarClock,
  CalendarDays,
  Camera,
  Check,
  Minus,
  X,
  Flame,
  Languages,
  ReceiptText,
  ShoppingCart,
  Smartphone,
  Trophy,
  Users,
  type LucideIcon,
} from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAppConfig } from '@/features/auth/api'
import AppBackground from '@/layouts/AppBackground.vue'
import { queryClient } from '@/shared/api/queryClient'
import { setLocale, type Locale } from '@/shared/i18n'
import AppButton from '@/shared/ui/AppButton.vue'
import AppLogo from '@/shared/ui/AppLogo.vue'
import ChatDemo from '../components/ChatDemo.vue'
import { vReveal } from '../reveal'

const { t, locale } = useI18n()
const config = useAppConfig()

/** Straight to the bot when the server names it; otherwise the login page (it has the widget). */
const botUrl = computed(() => {
  const name = config.data.value?.bot_username
  return name ? `https://t.me/${name}` : undefined
})

const languages: { value: Locale; label: string }[] = [
  { value: 'id', label: 'ID' },
  { value: 'en', label: 'EN' },
]
function pickLanguage(l: Locale) {
  if (setLocale(l, { persist: true })) void queryClient.invalidateQueries()
}

const steps = ['login', 'chat', 'see'] as const
const examples = ['single', 'many', 'wallet', 'income', 'receipt', 'summary'] as const
/** Screens shown big, each with a picture; the order alternates text left / right. */
const tour = [
  { key: 'summary', h: 1385 },
  { key: 'goals', h: 992 },
  { key: 'transactions', h: 1385 },
  { key: 'debts', h: 900 },
] as const
/** Everything else, in a compact list. */
const features: { key: string; icon: LucideIcon }[] = [
  { key: 'budget', icon: ReceiptText },
  { key: 'bills', icon: CalendarClock },
  { key: 'groups', icon: Users },
  { key: 'afford', icon: ShoppingCart },
  { key: 'challenges', icon: Trophy },
  { key: 'streak', icon: Flame },
  { key: 'transfer', icon: ArrowLeftRight },
  { key: 'receipt', icon: Camera },
  { key: 'reminders', icon: Bell },
  { key: 'payday', icon: CalendarDays },
  { key: 'install', icon: Smartphone },
  { key: 'language', icon: Languages },
]
const compareRows = ['how', 'category', 'install', 'together', 'insight', 'import'] as const
const compareCols = ['apps', 'sheet'] as const
type Verdict = 'no' | 'some'
/** How the other ways fare on each point: missing (✕) or only in some apps (–). */
const verdicts: Record<
  (typeof compareRows)[number],
  Record<(typeof compareCols)[number], Verdict>
> = {
  how: { apps: 'no', sheet: 'no' },
  category: { apps: 'no', sheet: 'no' },
  install: { apps: 'no', sheet: 'no' },
  together: { apps: 'some', sheet: 'no' },
  insight: { apps: 'some', sheet: 'no' },
  import: { apps: 'some', sheet: 'no' },
}
const privacy = ['identity', 'names', 'messages', 'hide'] as const
const year = new Date().getFullYear()
</script>

<template>
  <AppBackground />
  <div class="landing min-h-dvh text-fg">
    <header
      class="wrap flex items-center justify-between gap-4 pt-[max(1.25rem,env(safe-area-inset-top))]"
    >
      <RouterLink to="/" class="flex items-center gap-3 rounded-control" aria-label="kemanaduit.id">
        <AppLogo :size="40" />
        <span class="wordmark font-display text-lg">kemanaduit.id</span>
      </RouterLink>
      <div class="flex items-center gap-2">
        <div class="glass flex rounded-full p-1" role="group" :aria-label="t('auth.language')">
          <button
            v-for="l in languages"
            :key="l.value"
            type="button"
            :lang="l.value"
            :aria-pressed="locale === l.value"
            :class="[
              'h-9 min-w-9 rounded-full px-2.5 text-xs font-semibold transition-colors',
              locale === l.value ? 'bg-fg text-on-accent' : 'text-fg-muted hover:text-fg',
            ]"
            @click="pickLanguage(l.value)"
          >
            {{ l.label }}
          </button>
        </div>
        <AppButton variant="ghost" size="sm" to="/login">{{ t('landing.login') }}</AppButton>
      </div>
    </header>

    <main>
      <section class="wrap hero grid items-center gap-12 lg:grid-cols-[1.05fr_1fr] lg:gap-16">
        <div class="max-w-xl">
          <h1 class="hero-title font-display text-fg">{{ t('landing.hero.title') }}</h1>
          <p class="mt-6 text-lg leading-relaxed text-fg-muted">{{ t('landing.hero.body') }}</p>
          <div class="cta mt-9">
            <AppButton v-if="botUrl" variant="accent" size="lg" :href="botUrl">
              {{ t('landing.hero.telegram') }}
            </AppButton>
            <AppButton :variant="botUrl ? 'ghost' : 'accent'" size="lg" to="/login">
              {{ t('landing.hero.web') }}
            </AppButton>
          </div>
          <p class="mt-5 text-sm text-fg-subtle">{{ t('landing.hero.note') }}</p>
        </div>
        <div class="flex justify-center lg:justify-end">
          <ChatDemo />
        </div>
      </section>

      <section class="wrap section" aria-labelledby="steps-title">
        <h2 id="steps-title" class="section-title font-display">{{ t('landing.steps.title') }}</h2>
        <ol class="mt-10 grid gap-10 md:grid-cols-3 md:gap-8">
          <li
            v-for="(s, i) in steps"
            :key="s"
            v-reveal
            :style="{ '--d': `${i * 120}ms` }"
            class="border-t border-glass-border pt-6"
          >
            <span class="step-no font-display text-accent" aria-hidden="true">{{ i + 1 }}</span>
            <h3 class="mt-3 font-display text-xl">{{ t(`landing.steps.${s}.title`) }}</h3>
            <p class="mt-2 leading-relaxed text-fg-muted">{{ t(`landing.steps.${s}.body`) }}</p>
          </li>
        </ol>
      </section>

      <section class="wrap section" aria-labelledby="examples-title">
        <div class="max-w-2xl">
          <h2 id="examples-title" class="section-title font-display">
            {{ t('landing.examples.title') }}
          </h2>
          <p class="mt-4 text-lg leading-relaxed text-fg-muted">{{ t('landing.examples.body') }}</p>
        </div>
        <ul class="mt-10 max-w-4xl">
          <li
            v-for="(e, i) in examples"
            :key="e"
            v-reveal="'chat'"
            :style="{ '--d': `${i * 90}ms` }"
            class="example grid items-center gap-3 border-b border-glass-border py-5 sm:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] sm:gap-8"
          >
            <p
              class="ex-msg w-fit rounded-[18px] rounded-br-md bg-accent px-4 py-2 text-[15px] font-medium text-on-accent"
            >
              {{ t(`landing.examples.${e}.message`) }}
            </p>
            <p class="ex-result leading-relaxed text-fg">
              {{ t(`landing.examples.${e}.result`) }}
            </p>
          </li>
        </ul>
      </section>

      <section class="wrap section" aria-labelledby="dashboard-title">
        <div class="max-w-2xl">
          <h2 id="dashboard-title" class="section-title font-display">
            {{ t('landing.dashboard.title') }}
          </h2>
          <p class="mt-4 text-lg leading-relaxed text-fg-muted">
            {{ t('landing.dashboard.body') }}
          </p>
        </div>
        <!-- Desktop and phone side by side: the same account on both. -->
        <div class="showcase relative mt-12">
          <img
            v-reveal="'tilt'"
            src="/landing/overview.webp"
            width="1920"
            height="1200"
            loading="lazy"
            decoding="async"
            :alt="t('landing.dashboard.altDesktop')"
            class="shot w-full"
          />
          <img
            v-reveal="'phone'"
            src="/landing/overview-mobile.webp"
            width="780"
            height="1688"
            loading="lazy"
            decoding="async"
            :alt="t('landing.dashboard.altMobile')"
            class="phone shot"
          />
        </div>
      </section>

      <section class="wrap section" aria-labelledby="tour-title">
        <h2 id="tour-title" class="sr-only">{{ t('landing.tour.title') }}</h2>
        <div class="flex flex-col gap-20 lg:gap-28">
          <article
            v-for="(f, i) in tour"
            :key="f.key"
            :class="[
              'grid items-center gap-8 lg:gap-14',
              i % 2 === 1
                ? 'lg:grid-cols-[minmax(0,7fr)_minmax(0,5fr)]'
                : 'lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)]',
            ]"
          >
            <div v-reveal :class="['max-w-lg', i % 2 === 1 && 'lg:order-2']">
              <h3 class="tour-title font-display">{{ t(`landing.tour.${f.key}.title`) }}</h3>
              <p class="mt-4 text-lg leading-relaxed text-fg-muted">
                {{ t(`landing.tour.${f.key}.body`) }}
              </p>
              <p class="mt-5 text-[15px] text-fg-subtle">
                <span class="rounded-md bg-glass px-2 py-1 text-fg">{{
                  t(`landing.tour.${f.key}.bot`)
                }}</span>
              </p>
            </div>
            <!-- Observed on the wrapper: a clipped element reads as invisible to the observer. -->
            <div v-reveal="i % 2 === 1 ? 'wipe-right' : 'wipe-left'">
              <img
                :src="`/landing/${f.key}.webp`"
                width="1800"
                :height="f.h"
                loading="lazy"
                decoding="async"
                :alt="t(`landing.tour.${f.key}.alt`)"
                class="shot w-full"
              />
            </div>
          </article>
        </div>
      </section>

      <section class="wrap section" aria-labelledby="features-title">
        <div class="max-w-2xl">
          <h2 id="features-title" class="section-title font-display">
            {{ t('landing.features.title') }}
          </h2>
          <p class="mt-4 text-lg leading-relaxed text-fg-muted">{{ t('landing.features.body') }}</p>
        </div>
        <ul class="mt-10 grid gap-x-10 gap-y-9 sm:grid-cols-2 lg:grid-cols-3">
          <li
            v-for="(f, i) in features"
            :key="f.key"
            v-reveal
            :style="{ '--d': `${(i % 3) * 90}ms` }"
            class="flex gap-4"
          >
            <component
              :is="f.icon"
              :size="24"
              class="mt-0.5 shrink-0 text-accent-2"
              aria-hidden="true"
            />
            <div>
              <h3 class="font-display text-lg">{{ t(`landing.features.${f.key}.title`) }}</h3>
              <p class="mt-1.5 leading-relaxed text-fg-muted">
                {{ t(`landing.features.${f.key}.body`) }}
              </p>
            </div>
          </li>
        </ul>
      </section>

      <section class="wrap section" aria-labelledby="compare-title">
        <div class="max-w-2xl">
          <h2 id="compare-title" class="section-title font-display">
            {{ t('landing.compare.title') }}
          </h2>
          <p class="mt-4 text-lg leading-relaxed text-fg-muted">{{ t('landing.compare.body') }}</p>
        </div>

        <!-- Wide screens: a real table, Kemanaduit's column lit. -->
        <div v-reveal="'group'" class="compare mt-10 hidden md:block">
          <table class="w-full border-separate border-spacing-0 text-left">
            <thead>
              <tr>
                <th scope="col" class="w-[22%] pb-4" />
                <th
                  scope="col"
                  class="us us-top w-[30%] px-5 pt-5 pb-4 font-display text-lg text-on-accent"
                >
                  Kemanaduit
                </th>
                <th
                  v-for="c in compareCols"
                  :key="c"
                  scope="col"
                  class="w-[24%] px-5 pb-4 font-display text-lg text-fg-muted"
                >
                  {{ t(`landing.compare.cols.${c}`) }}
                </th>
              </tr>
            </thead>
            <tbody>
              <tr
                v-for="(r, i) in compareRows"
                :key="r"
                :class="['compare-row', i === compareRows.length - 1 && 'last']"
                :style="{ '--d': `${200 + i * 90}ms` }"
              >
                <th
                  scope="row"
                  class="border-t border-glass-border py-4 pr-4 font-semibold text-fg"
                >
                  {{ t(`landing.compare.rows.${r}.label`) }}
                </th>
                <td class="us px-5 py-4 font-semibold text-on-accent">
                  <span class="flex gap-2.5">
                    <Check :size="20" class="mt-0.5 shrink-0" aria-hidden="true" />
                    {{ t(`landing.compare.rows.${r}.us`) }}
                  </span>
                </td>
                <td
                  v-for="c in compareCols"
                  :key="c"
                  class="border-t border-glass-border px-5 py-4 text-fg-subtle"
                >
                  <span class="flex gap-2.5">
                    <component
                      :is="verdicts[r][c] === 'no' ? X : Minus"
                      :size="18"
                      :class="[
                        'mt-0.5 shrink-0',
                        verdicts[r][c] === 'no' ? 'text-expense' : 'text-warn',
                      ]"
                      :aria-label="t(`landing.compare.verdict.${verdicts[r][c]}`)"
                    />
                    {{ t(`landing.compare.rows.${r}.${c}`) }}
                  </span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <!-- Phones: one block per point, Kemanaduit's answer first. -->
        <ul class="mt-8 flex flex-col gap-4 md:hidden">
          <li v-for="r in compareRows" :key="r" v-reveal class="glass rounded-inner p-5">
            <h3 class="font-display text-base text-fg">
              {{ t(`landing.compare.rows.${r}.label`) }}
            </h3>
            <p
              class="mt-3 flex gap-2 rounded-control bg-accent px-3.5 py-2.5 font-semibold text-on-accent"
            >
              <Check :size="18" class="mt-0.5 shrink-0" aria-hidden="true" />
              {{ t(`landing.compare.rows.${r}.us`) }}
            </p>
            <dl class="mt-3 space-y-2 text-sm">
              <div v-for="c in compareCols" :key="c" class="flex gap-2.5">
                <component
                  :is="verdicts[r][c] === 'no' ? X : Minus"
                  :size="16"
                  :class="[
                    'mt-0.5 shrink-0',
                    verdicts[r][c] === 'no' ? 'text-expense' : 'text-warn',
                  ]"
                  :aria-label="t(`landing.compare.verdict.${verdicts[r][c]}`)"
                />
                <div>
                  <dt class="text-fg-subtle">{{ t(`landing.compare.cols.${c}`) }}</dt>
                  <dd class="text-fg-muted">
                    {{ t(`landing.compare.rows.${r}.${c}`) }}
                  </dd>
                </div>
              </div>
            </dl>
          </li>
        </ul>
      </section>

      <section class="wrap section" aria-labelledby="privacy-title">
        <div class="glass rounded-card p-7 sm:p-12">
          <h2 id="privacy-title" class="section-title max-w-2xl font-display">
            {{ t('landing.privacy.title') }}
          </h2>
          <ul class="mt-8 grid gap-x-12 gap-y-6 md:grid-cols-2">
            <li v-for="p in privacy" :key="p">
              <h3 class="font-display text-lg">{{ t(`landing.privacy.${p}.title`) }}</h3>
              <p class="mt-1.5 leading-relaxed text-fg-muted">
                {{ t(`landing.privacy.${p}.body`) }}
              </p>
            </li>
          </ul>
        </div>
      </section>

      <section class="wrap section closing" aria-labelledby="cta-title">
        <h2 id="cta-title" class="closing-title max-w-3xl font-display">
          {{ t('landing.cta.title') }}
        </h2>
        <div class="cta mt-8">
          <AppButton v-if="botUrl" variant="accent" size="lg" :href="botUrl">
            {{ t('landing.hero.telegram') }}
          </AppButton>
          <AppButton :variant="botUrl ? 'ghost' : 'accent'" size="lg" to="/login">
            {{ t('landing.hero.web') }}
          </AppButton>
        </div>
      </section>
    </main>

    <footer
      class="wrap flex flex-wrap items-center justify-between gap-3 border-t border-glass-border py-8 pb-[max(2rem,env(safe-area-inset-bottom))] text-sm text-fg-subtle"
    >
      <span>© {{ year }} kemanaduit.id</span>
      <span>{{ t('landing.footer') }}</span>
    </footer>
  </div>
</template>

<style scoped>
.wrap {
  width: 100%;
  max-width: 72rem;
  margin-inline: auto;
  padding-inline: 1.25rem;
}
@media (min-width: 640px) {
  .wrap {
    padding-inline: 2rem;
  }
}

.hero {
  padding-block: 4rem 5rem;
}
@media (min-width: 1024px) {
  .hero {
    min-height: calc(100dvh - 5rem);
    padding-block: 3rem;
  }
}

/*
 * Nothing may stick out sideways: a wider page makes phones zoom out to fit it (the phone
 * mockup slides in from the right).
 */
.landing {
  overflow-x: clip;
}

/* The wordmark gives way on narrow phones so the language switch and "Masuk" still fit. */
@media (max-width: 399px) {
  .wordmark {
    display: none;
  }
}

/* Call-to-action pair: side by side, even on phones. */
.cta {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
}
@media (max-width: 519px) {
  .cta {
    display: grid;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    gap: 0.5rem;
  }
  .cta > * {
    height: 3.25rem;
    padding-inline: 0.5rem;
    font-size: 15px;
  }
}
@media (max-width: 359px) {
  .cta > * {
    font-size: 14px;
  }
}

/* Sora 600 is the only display weight loaded; size and tight leading carry the hierarchy. */
.hero-title {
  font-size: clamp(2.6rem, 6.4vw, 4.5rem);
  line-height: 1.02;
  letter-spacing: -0.035em;
  text-wrap: balance;
}

.section {
  padding-block: 4.5rem;
}
@media (min-width: 1024px) {
  .section {
    padding-block: 6rem;
  }
}

.section-title {
  font-size: clamp(1.9rem, 3.6vw, 2.75rem);
  line-height: 1.1;
  letter-spacing: -0.025em;
  text-wrap: balance;
}

.step-no {
  font-size: 3rem;
  line-height: 1;
  letter-spacing: -0.04em;
}

/* Screenshots: the app's own card radius, a hairline edge and a deep shadow. */
.shot {
  height: auto;
  border: 1px solid var(--color-glass-border);
  border-radius: var(--radius-inner);
  box-shadow: 0 30px 80px rgb(0 0 0 / 0.5);
}

.showcase {
  padding-right: 0;
}
.phone {
  position: absolute;
  right: -1%;
  bottom: -8%;
  width: 21%;
  border-radius: 28px;
}
@media (max-width: 640px) {
  .phone {
    right: 0;
    width: 34%;
    bottom: -14%;
    border-radius: 18px;
  }
}

.tour-title {
  font-size: clamp(1.6rem, 2.8vw, 2.2rem);
  line-height: 1.12;
  letter-spacing: -0.02em;
  text-wrap: balance;
}

.closing-title {
  font-size: clamp(2.2rem, 5vw, 3.75rem);
  line-height: 1.05;
  letter-spacing: -0.03em;
  text-wrap: balance;
}
/*
 * Scroll entrances (see reveal.ts). Each kind fits what it shows: the dashboard tilts up
 * flat like a laptop lid, the phone slides in after it, screenshots wipe open from the
 * side their text is on, chat examples pop in like messages. Played once.
 */
[data-reveal] {
  transition:
    opacity 700ms var(--ease-out),
    transform 900ms var(--ease-out),
    clip-path 1000ms var(--ease-out);
  transition-delay: var(--d, 0ms);
}
[data-reveal='rise']:not(.is-in) {
  opacity: 0;
  transform: translateY(28px);
}
[data-reveal='tilt'] {
  transform-origin: 50% 100%;
}
[data-reveal='tilt']:not(.is-in) {
  opacity: 0;
  transform: perspective(1600px) rotateX(16deg) translateY(48px) scale(0.94);
}
[data-reveal='phone'] {
  transition-delay: 450ms;
}
[data-reveal='phone']:not(.is-in) {
  opacity: 0;
  transform: translate(48px, 36px) rotate(6deg);
}
[data-reveal='phone'].is-in {
  animation: float 6s ease-in-out 1.6s infinite;
}
[data-reveal^='wipe'] img {
  transition:
    opacity 700ms var(--ease-out),
    transform 1000ms var(--ease-out),
    clip-path 1000ms var(--ease-out);
}
[data-reveal='wipe-left']:not(.is-in) img {
  opacity: 0.2;
  clip-path: inset(0 0 0 100% round var(--radius-inner));
  transform: scale(1.04);
}
[data-reveal='wipe-right']:not(.is-in) img {
  opacity: 0.2;
  clip-path: inset(0 100% 0 0 round var(--radius-inner));
  transform: scale(1.04);
}
[data-reveal^='wipe'].is-in img {
  clip-path: inset(0 0 0 0 round var(--radius-inner));
}
[data-reveal='chat'] .ex-msg,
[data-reveal='chat'] .ex-result {
  transition:
    opacity 500ms var(--ease-out),
    transform 600ms var(--ease-spring);
}
[data-reveal='chat'] .ex-msg {
  transform-origin: 0 100%;
  transition-delay: var(--d, 0ms);
}
[data-reveal='chat'] .ex-result {
  transition-delay: calc(var(--d, 0ms) + 260ms);
}
[data-reveal='chat']:not(.is-in) .ex-msg {
  opacity: 0;
  transform: scale(0.7) translateY(10px);
}
[data-reveal='chat']:not(.is-in) .ex-result {
  opacity: 0;
  transform: translateX(-12px);
}
.compare .compare-row > * {
  transition:
    opacity 500ms var(--ease-out),
    transform 600ms var(--ease-out);
  transition-delay: var(--d, 0ms);
}
.compare:not(.is-in) .compare-row > * {
  opacity: 0;
  transform: translateY(14px);
}

@keyframes float {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-10px);
  }
}

@media (prefers-reduced-motion: reduce) {
  [data-reveal],
  [data-reveal] * {
    transition: none !important;
    animation: none !important;
  }
}

/* The lime Kemanaduit column of the comparison table. */
.us {
  background: var(--color-accent);
  vertical-align: top;
  box-shadow:
    -14px 0 40px -18px rgb(212 247 92 / 0.45),
    14px 0 40px -18px rgb(212 247 92 / 0.45);
}
.compare-row .us {
  border-top: 1px solid rgb(0 0 0 / 0.1);
}
.us-top {
  border-radius: var(--radius-inner) var(--radius-inner) 0 0;
}
.compare-row.last .us {
  border-radius: 0 0 var(--radius-inner) var(--radius-inner);
}
.compare td,
.compare th[scope='row'] {
  vertical-align: top;
}
</style>
