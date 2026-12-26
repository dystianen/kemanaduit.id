<script setup lang="ts">
import {
  CalendarDays,
  CircleCheck,
  PartyPopper,
  PiggyBank,
  Repeat,
  Send,
  WalletCards,
  type LucideIcon,
} from 'lucide-vue-next'
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { authApi } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import AppButton from '@/shared/ui/AppButton.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import StepBudgets from '../components/StepBudgets.vue'
import StepCycle from '../components/StepCycle.vue'
import StepRecurring from '../components/StepRecurring.vue'
import StepTelegram from '../components/StepTelegram.vue'
import StepWallets from '../components/StepWallets.vue'
import { useSetupChecklist, type SetupStep } from '../lib/useSetupChecklist'

const session = useSessionStore()
const route = useRoute()
const router = useRouter()
const toast = useToast()
const { t } = useI18n()
const { ready, steps, done } = useSetupChecklist()

type Screen = SetupStep | 'finish'
const screens = computed<Screen[]>(() => [...steps.value, 'finish'])
const current = computed<Screen>(() => {
  const q = route.query.step
  return screens.value.includes(q as Screen) ? (q as Screen) : screens.value[0]!
})
const index = computed(() => screens.value.indexOf(current.value))
const stepCount = computed(() => steps.value.length)

const icons: Record<Screen, LucideIcon> = {
  telegram: Send,
  cycle: CalendarDays,
  wallets: WalletCards,
  budgets: PiggyBank,
  recurring: Repeat,
  finish: PartyPopper,
}

function go(s: Screen) {
  void router.replace({ name: 'setup', query: { step: s } })
}
const next = () => go(screens.value[Math.min(index.value + 1, screens.value.length - 1)]!)
const back = () => go(screens.value[Math.max(index.value - 1, 0)]!)

/** Finishing or skipping both mark the guide done, so it is not offered again. */
async function finish() {
  try {
    if (session.me?.onboarded === false) session.setMe(await authApi.finishOnboarding())
  } catch {
    // Not fatal: the guide may show again next time.
  }
  await router.push({ name: 'overview' })
  if (current.value === 'finish') toast.success(t('setup.finish.toast'))
}

// Keep the step in the URL so a refresh (or a checklist link) lands on the same step.
watch(
  [current, ready],
  ([s, r]) => {
    if (r && route.name === 'setup' && route.query.step !== s) go(s)
  },
  { immediate: true },
)
</script>

<template>
  <div v-if="!ready" class="mx-auto flex w-full max-w-2xl flex-col gap-5">
    <Skeleton rounded="card" class="h-80" />
  </div>
  <div v-else class="mx-auto flex w-full max-w-2xl flex-col gap-5" data-test="setup-page">
    <div class="flex items-center justify-between gap-3">
      <p class="text-sm text-fg-muted" data-test="setup-progress">
        <template v-if="current !== 'finish'">
          {{ t('setup.progress', { n: index + 1, total: stepCount }) }}
        </template>
        <template v-else>{{ t('setup.finish.kicker') }}</template>
      </p>
      <button
        v-if="current !== 'finish'"
        type="button"
        class="h-11 rounded-full px-3 text-sm font-semibold text-fg-muted transition-colors hover:text-fg"
        data-test="setup-skip-all"
        @click="finish"
      >
        {{ t('setup.skipAll') }}
      </button>
    </div>

    <ol class="flex gap-1.5" :aria-label="t('setup.stepsAria')">
      <li
        v-for="(s, i) in steps"
        :key="s"
        :class="[
          'h-1.5 flex-1 rounded-full transition-colors',
          i < index || current === 'finish'
            ? 'bg-accent'
            : i === index
              ? 'bg-accent/60'
              : 'bg-glass-strong',
        ]"
        :aria-current="s === current ? 'step' : undefined"
      >
        <span class="sr-only">{{ t(`setup.${s}.title`) }}</span>
      </li>
    </ol>

    <GlassCard as="section" padding="none" class="p-5 md:p-8" aria-labelledby="setup-title">
      <div class="flex items-start gap-4">
        <span
          class="grid size-12 shrink-0 place-items-center rounded-control bg-accent/15 text-accent"
          aria-hidden="true"
        >
          <component :is="icons[current]" :size="22" :stroke-width="1.75" />
        </span>
        <div class="min-w-0">
          <h2 id="setup-title" class="flex items-center gap-2 text-xl text-fg">
            {{ t(`setup.${current}.title`) }}
            <CircleCheck
              v-if="current !== 'finish' && current !== 'cycle' && done[current]"
              :size="20"
              :stroke-width="2"
              class="text-income"
              :aria-label="t('setup.doneMark')"
            />
          </h2>
          <p class="mt-1 text-sm text-fg-muted">{{ t(`setup.${current}.desc`) }}</p>
        </div>
      </div>

      <div class="mt-6">
        <StepTelegram v-if="current === 'telegram'" :linked="done.telegram" />
        <StepCycle v-else-if="current === 'cycle'" />
        <StepWallets v-else-if="current === 'wallets'" />
        <StepBudgets v-else-if="current === 'budgets'" />
        <StepRecurring v-else-if="current === 'recurring'" />
        <div v-else class="flex flex-col gap-4" data-test="setup-finish">
          <ul class="flex flex-col gap-2">
            <li
              v-for="s in steps.filter((x) => x !== 'cycle')"
              :key="s"
              class="flex items-center gap-3 rounded-inner bg-glass px-3 py-2.5 text-sm"
              data-test="setup-finish-item"
            >
              <CircleCheck
                :size="18"
                :stroke-width="2"
                :class="done[s] ? 'text-income' : 'text-fg-subtle/50'"
                aria-hidden="true"
              />
              <span class="min-w-0 flex-1 text-fg">{{ t(`setup.${s}.title`) }}</span>
              <button
                v-if="!done[s]"
                type="button"
                class="shrink-0 text-xs font-semibold text-accent hover:underline"
                @click="go(s)"
              >
                {{ t('setup.finish.doNow') }}
              </button>
              <span v-else class="shrink-0 text-xs text-fg-subtle">{{ t('setup.finish.ok') }}</span>
            </li>
          </ul>
          <p class="text-sm text-fg-muted">{{ t('setup.finish.tip') }}</p>
        </div>
      </div>
    </GlassCard>

    <div class="flex items-center justify-between gap-3">
      <AppButton v-if="index > 0" variant="ghost" data-test="setup-back" @click="back">
        {{ t('setup.back') }}
      </AppButton>
      <span v-else />
      <div class="flex items-center gap-2">
        <AppButton
          v-if="current !== 'finish' && current !== 'cycle' && !done[current]"
          variant="ghost"
          data-test="setup-later"
          @click="next"
        >
          {{ t('setup.later') }}
        </AppButton>
        <AppButton
          v-if="current !== 'finish'"
          variant="accent"
          data-test="setup-next"
          @click="next"
        >
          {{ t('setup.next') }}
        </AppButton>
        <AppButton v-else variant="accent" data-test="setup-done" @click="finish">
          {{ t('setup.finish.cta') }}
        </AppButton>
      </div>
    </div>
  </div>
</template>
