<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { TxKind } from '@/shared/api/types'

defineProps<{ label: string }>()
const model = defineModel<TxKind>({ required: true })
const { t } = useI18n()

const kinds: { value: TxKind; labelKey: string }[] = [
  { value: 'expense', labelKey: 'common.expense' },
  { value: 'income', labelKey: 'common.income' },
]
</script>

<template>
  <div class="glass flex rounded-full p-1" role="group" :aria-label="label">
    <button
      v-for="k in kinds"
      :key="k.value"
      type="button"
      :data-test="`kind-${k.value}`"
      :aria-pressed="model === k.value"
      :class="[
        'h-11 flex-1 rounded-full px-4 text-sm font-semibold transition-colors',
        model === k.value ? 'bg-fg text-on-accent' : 'text-fg-muted hover:text-fg',
      ]"
      @click="model = k.value"
    >
      {{ t(k.labelKey) }}
    </button>
  </div>
</template>
