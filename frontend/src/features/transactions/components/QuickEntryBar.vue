<script setup lang="ts">
import { MessageSquareText } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'
import { useTxComposer } from '../composer'

/** Looks like a text box; opens quick entry (the modal holds the real input). */
const composer = useTxComposer()
const { t } = useI18n()
</script>

<template>
  <button
    type="button"
    data-test="quick-bar"
    aria-haspopup="dialog"
    class="flex h-14 w-full items-center gap-3 rounded-control border border-glass-border bg-glass px-4 text-left text-[15px] text-fg-subtle transition-colors hover:border-fg-subtle/50 hover:text-fg-muted focus-visible:border-accent"
    @click="composer.openNew()"
  >
    <MessageSquareText
      :size="20"
      :stroke-width="1.75"
      class="shrink-0 text-accent"
      aria-hidden="true"
    />
    <span class="truncate">{{ t('transactions.quick.bar') }}</span>
  </button>
</template>
