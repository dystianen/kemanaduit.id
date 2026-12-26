<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { EyeOff } from 'lucide-vue-next'
import { computed } from 'vue'
import { amountsHidden, hideOnOpen, setAmountsHidden, setHideOnOpen } from '@/shared/lib/privacy'
import GlassCard from '@/shared/ui/GlassCard.vue'

const { t } = useI18n()

const rows = computed(() => [
  {
    key: 'now',
    on: amountsHidden.value,
    title: t('privacy.now'),
    desc: t('privacy.nowDesc'),
    toggle: () => setAmountsHidden(!amountsHidden.value),
  },
  {
    key: 'on-open',
    on: hideOnOpen.value,
    title: t('privacy.onOpen'),
    desc: t('privacy.onOpenDesc'),
    toggle: () => setHideOnOpen(!hideOnOpen.value),
  },
])
</script>

<template>
  <GlassCard
    as="section"
    padding="none"
    class="p-5 md:p-6"
    aria-labelledby="privacy-heading"
    data-test="privacy-card"
  >
    <h2 id="privacy-heading" class="flex items-center gap-2 text-xl text-fg">
      <EyeOff class="text-accent" :size="20" :stroke-width="1.75" aria-hidden="true" />
      {{ t('privacy.title') }}
    </h2>
    <p class="mt-1 text-sm text-fg-muted">{{ t('privacy.desc') }}</p>

    <ul class="mt-4 flex flex-col gap-2">
      <li
        v-for="r in rows"
        :key="r.key"
        class="flex items-start gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
      >
        <div class="min-w-0 flex-1">
          <p :id="`privacy-${r.key}-label`" class="text-sm font-semibold text-fg">{{ r.title }}</p>
          <p class="mt-0.5 text-xs text-fg-muted">{{ r.desc }}</p>
        </div>
        <button
          type="button"
          role="switch"
          :aria-checked="r.on"
          :aria-labelledby="`privacy-${r.key}-label`"
          :data-test="`privacy-${r.key}`"
          :class="[
            'relative mt-0.5 h-7 w-12 shrink-0 rounded-full transition-colors',
            r.on ? 'bg-accent' : 'bg-glass-strong',
          ]"
          @click="r.toggle"
        >
          <span
            :class="[
              'absolute top-1 left-1 size-5 rounded-full transition-transform',
              r.on ? 'translate-x-5 bg-on-accent' : 'bg-fg-muted',
            ]"
            aria-hidden="true"
          />
        </button>
      </li>
    </ul>
  </GlassCard>
</template>
