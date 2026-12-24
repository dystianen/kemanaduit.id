<script setup lang="ts">
import type { TxKind } from '@/shared/api/types'

defineProps<{ label: string }>()
const model = defineModel<TxKind>({ required: true })

const kinds: { value: TxKind; label: string }[] = [
  { value: 'expense', label: 'Pengeluaran' },
  { value: 'income', label: 'Pemasukan' },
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
        model === k.value
          ? k.value === 'income'
            ? 'bg-income text-bg'
            : 'bg-expense text-bg'
          : 'text-fg-muted hover:text-fg',
      ]"
      @click="model = k.value"
    >
      {{ k.label }}
    </button>
  </div>
</template>
