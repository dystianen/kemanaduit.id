<script setup lang="ts">
import { CircleAlert, CircleCheck, Info, X } from 'lucide-vue-next'
import { useToast } from './useToast'

const { toasts, dismiss } = useToast()
const icons = { success: CircleCheck, error: CircleAlert, info: Info }
const tones = { success: 'text-income', error: 'text-expense', info: 'text-accent' }
</script>

<template>
  <div
    aria-live="polite"
    class="pointer-events-none fixed inset-x-0 bottom-[calc(6.5rem+env(safe-area-inset-bottom))] z-[60] flex flex-col items-center gap-2 px-4 md:top-6 md:right-6 md:bottom-auto md:left-auto md:items-end md:px-0"
  >
    <TransitionGroup
      enter-active-class="transition duration-200 ease-out"
      leave-active-class="transition duration-150 ease-out"
      enter-from-class="translate-y-2 opacity-0"
      leave-to-class="opacity-0"
    >
      <div
        v-for="t in toasts"
        :key="t.id"
        data-toast
        :role="t.tone === 'error' ? 'alert' : 'status'"
        class="glass-strong pointer-events-auto flex w-full max-w-sm items-center gap-3 rounded-inner py-2 pr-2 pl-4"
      >
        <component
          :is="icons[t.tone]"
          :class="['shrink-0', tones[t.tone]]"
          :size="20"
          :stroke-width="1.75"
        />
        <p class="min-w-0 flex-1 py-1.5 text-sm text-fg">{{ t.message }}</p>
        <button
          type="button"
          class="grid size-11 shrink-0 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-glass-strong hover:text-fg"
          aria-label="Tutup notifikasi"
          @click="dismiss(t.id)"
        >
          <X :size="18" :stroke-width="1.75" />
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>
