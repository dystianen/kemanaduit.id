<script setup lang="ts" generic="T extends string | number">
import { ChevronDown } from 'lucide-vue-next'
import { useId } from 'vue'

defineOptions({ inheritAttrs: false })

withDefaults(
  defineProps<{
    options: { value: T; label: string }[]
    label?: string
    error?: string | null
    hint?: string
    /** Adds an empty first option (value null). */
    placeholder?: string
    id?: string
  }>(),
  { label: undefined, error: null, hint: undefined, placeholder: undefined, id: undefined },
)
const model = defineModel<T | null>({ default: null })
const autoId = useId()
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <label v-if="label" :for="id ?? autoId" class="text-sm font-medium text-fg-muted">
      {{ label }}
    </label>
    <div class="relative">
      <select
        :id="id ?? autoId"
        v-model="model"
        v-bind="$attrs"
        :aria-invalid="error ? true : undefined"
        :aria-describedby="error || hint ? `${id ?? autoId}-msg` : undefined"
        :class="[
          'h-12 w-full appearance-none rounded-control border bg-glass pr-11 pl-4 text-[15px] text-fg transition-colors focus:bg-glass-strong focus:outline-none',
          error
            ? 'border-expense/70'
            : 'border-glass-border hover:border-fg-subtle/50 focus:border-accent',
        ]"
      >
        <option v-if="placeholder" :value="null">{{ placeholder }}</option>
        <option v-for="o in options" :key="o.value" :value="o.value">{{ o.label }}</option>
      </select>
      <ChevronDown
        class="pointer-events-none absolute top-1/2 right-4 -translate-y-1/2 text-fg-subtle"
        :size="18"
        :stroke-width="1.75"
        aria-hidden="true"
      />
    </div>
    <p v-if="error" :id="`${id ?? autoId}-msg`" class="text-sm text-expense" role="alert">
      {{ error }}
    </p>
    <p v-else-if="hint" :id="`${id ?? autoId}-msg`" class="text-sm text-fg-subtle">{{ hint }}</p>
  </div>
</template>
