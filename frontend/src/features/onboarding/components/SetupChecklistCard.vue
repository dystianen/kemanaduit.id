<script setup lang="ts">
import { ChevronRight, CircleCheck, ListChecks, X } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useSetupChecklist } from '../lib/useSetupChecklist'

/** Overview card listing the setup steps still to do, after the guide was closed. */
const { t } = useI18n()
const { items, done, doneCount, visible, hide } = useSetupChecklist()
</script>

<template>
  <section
    v-if="visible"
    class="glass reveal relative rounded-inner p-4 pr-14 md:col-span-6 md:p-5 md:pr-16 lg:col-span-12"
    aria-labelledby="setup-checklist-title"
    data-test="setup-checklist"
  >
    <div class="flex items-start gap-3">
      <span
        class="grid size-11 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
        aria-hidden="true"
      >
        <ListChecks :size="20" :stroke-width="1.75" />
      </span>
      <div class="min-w-0 flex-1">
        <h2 id="setup-checklist-title" class="text-[15px] font-semibold text-fg">
          {{ t('setup.checklist.title') }}
        </h2>
        <p class="mt-0.5 text-sm text-fg-muted">
          {{ t('setup.checklist.progress', { n: doneCount, total: items.length }) }}
        </p>
      </div>
    </div>
    <ul class="mt-3 grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
      <li v-for="s in items" :key="s">
        <RouterLink
          v-if="!done[s]"
          :to="{ name: 'setup', query: { step: s } }"
          class="flex h-11 items-center gap-2 rounded-inner bg-glass px-3 text-sm text-fg transition-colors hover:bg-glass-strong"
          :data-test="`setup-checklist-${s}`"
        >
          <span
            class="size-4 shrink-0 rounded-full border-2 border-fg-subtle/60"
            aria-hidden="true"
          />
          <span class="min-w-0 flex-1 truncate">{{ t(`setup.${s}.title`) }}</span>
          <ChevronRight :size="16" :stroke-width="1.75" class="text-fg-subtle" aria-hidden="true" />
        </RouterLink>
        <p
          v-else
          class="flex h-11 items-center gap-2 rounded-inner px-3 text-sm text-fg-subtle line-through"
        >
          <CircleCheck
            :size="16"
            :stroke-width="2"
            class="shrink-0 text-income"
            aria-hidden="true"
          />
          <span class="min-w-0 flex-1 truncate">{{ t(`setup.${s}.title`) }}</span>
        </p>
      </li>
    </ul>
    <button
      type="button"
      class="absolute top-2 right-2 grid size-11 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-glass-strong hover:text-fg"
      :aria-label="t('setup.checklist.hide')"
      data-test="setup-checklist-hide"
      @click="hide"
    >
      <X :size="18" :stroke-width="1.75" />
    </button>
  </section>
</template>
