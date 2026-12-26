<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { CircleAlert, CircleCheck, Info, X } from 'lucide-vue-next'
import { useToast } from './useToast'

const { toasts, dismiss } = useToast()
const { t } = useI18n()
function runAction(id: number, run: () => void) {
  dismiss(id)
  run()
}
const icons = { success: CircleCheck, error: CircleAlert, info: Info }
const tones = { success: 'text-income', error: 'text-expense', info: 'text-accent-2' }

/**
 * A leaving toast is pinned where it is and taken out of the flow, so the others slide into
 * its place with the move transition (transform only) while it slides out and fades.
 */
function pin(el: Element) {
  const node = el as HTMLElement
  node.style.width = `${node.offsetWidth}px`
  node.style.top = `${node.offsetTop}px`
  node.style.left = `${node.offsetLeft}px`
  node.style.position = 'absolute'
}
</script>

<template>
  <div
    aria-live="polite"
    class="pointer-events-none fixed inset-x-0 bottom-[calc(6.5rem+env(safe-area-inset-bottom))] z-[60] flex flex-col items-center gap-2 px-4 md:top-[max(1.5rem,env(safe-area-inset-top))] md:right-6 md:bottom-auto md:left-auto md:w-96 md:items-end md:px-0"
  >
    <TransitionGroup name="toast" @before-leave="pin">
      <div
        v-for="item in toasts"
        :key="item.id"
        data-toast
        :role="item.tone === 'error' ? 'alert' : 'status'"
        class="surface-raised pointer-events-auto flex w-full max-w-sm items-center gap-3 rounded-inner py-2 pr-2 pl-4"
      >
        <component
          :is="icons[item.tone]"
          :class="['shrink-0', tones[item.tone]]"
          :size="20"
          :stroke-width="1.75"
        />
        <p class="min-w-0 flex-1 py-1.5 text-sm text-fg">{{ item.message }}</p>
        <button
          v-if="item.action"
          type="button"
          data-toast-action
          class="min-h-11 shrink-0 rounded-full px-3 text-sm font-semibold text-accent transition-colors hover:bg-glass-strong"
          @click="runAction(item.id, item.action.run)"
        >
          {{ item.action.label }}
        </button>
        <button
          type="button"
          class="grid size-11 shrink-0 place-items-center rounded-full text-fg-subtle transition-colors hover:bg-glass-strong hover:text-fg"
          :aria-label="t('common.dismissToast')"
          @click="dismiss(item.id)"
        >
          <X :size="18" :stroke-width="1.75" />
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>

<style scoped>
/* Mobile: in from the bottom. ≥768 px: in from the right (top-right stack). */
.toast-move,
.toast-enter-active {
  transition:
    transform var(--duration-slow) var(--ease-out),
    opacity var(--duration-base) var(--ease-out);
}
.toast-leave-active {
  transition:
    transform var(--duration-base) var(--ease-out),
    opacity var(--duration-fast) var(--ease-out);
}
.toast-enter-from {
  opacity: 0;
  transform: translateY(16px) scale(0.98);
}
.toast-leave-to {
  opacity: 0;
  transform: translateY(12px) scale(0.98);
}
@media (width >= 48rem) {
  .toast-enter-from {
    transform: translateX(24px);
  }
  .toast-leave-to {
    transform: translateX(32px);
  }
}
</style>
