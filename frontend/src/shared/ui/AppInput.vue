<script setup lang="ts">
import { useId } from 'vue'

defineOptions({ inheritAttrs: false })

withDefaults(
  defineProps<{
    label?: string
    error?: string | null
    hint?: string
    /** Short text shown inside the field before the value, e.g. "Rp". */
    prefix?: string
    id?: string
  }>(),
  { label: undefined, error: null, hint: undefined, prefix: undefined, id: undefined },
)
const model = defineModel<string | number | null>({ default: '' })
const autoId = useId()
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <label v-if="label" :for="id ?? autoId" class="text-sm font-medium text-fg-muted">
      {{ label }}
    </label>
    <div
      :class="[
        'flex h-12 items-center gap-2 rounded-control border bg-glass px-4 transition-colors focus-within:bg-glass-strong',
        error
          ? 'border-expense/70'
          : 'border-glass-border hover:border-fg-subtle/50 focus-within:border-accent',
      ]"
    >
      <span v-if="prefix" class="text-fg-subtle select-none">{{ prefix }}</span>
      <input
        :id="id ?? autoId"
        v-model="model"
        v-bind="$attrs"
        :aria-invalid="error ? true : undefined"
        :aria-describedby="error || hint ? `${id ?? autoId}-msg` : undefined"
        class="h-full min-w-0 flex-1 bg-transparent text-[15px] text-fg placeholder:text-fg-subtle focus:outline-none focus-visible:outline-none"
      />
      <slot name="suffix" />
    </div>
    <p v-if="error" :id="`${id ?? autoId}-msg`" class="text-sm text-expense" role="alert">
      {{ error }}
    </p>
    <p v-else-if="hint" :id="`${id ?? autoId}-msg`" class="text-sm text-fg-subtle">{{ hint }}</p>
  </div>
</template>
