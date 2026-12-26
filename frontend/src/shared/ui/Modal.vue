<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { X } from 'lucide-vue-next'
import { nextTick, onBeforeUnmount, ref, useId, watch } from 'vue'
import { motionMs } from '@/shared/lib/motion'
import { isTopModal, pushModal, removeModal } from './modalStack'

const props = withDefaults(
  defineProps<{
    open: boolean
    title: string
    description?: string
    size?: 'sm' | 'md' | 'lg'
  }>(),
  { description: undefined, size: 'md' },
)
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()

const titleId = useId()
const descId = useId()
const panel = ref<HTMLElement | null>(null)
const body = ref<HTMLElement | null>(null)
const backdrop = ref<HTMLElement | null>(null)
let returnFocus: HTMLElement | null = null
const stackId = Symbol('modal')

const FOCUSABLE =
  'a[href], button:not([disabled]), input:not([disabled]):not([type="hidden"]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'

function focusables(): HTMLElement[] {
  return panel.value ? Array.from(panel.value.querySelectorAll<HTMLElement>(FOCUSABLE)) : []
}

/** Touch devices: focusing a field opens the keyboard mid-slide, which shoves the sheet up. */
const touchDevice = () =>
  typeof window.matchMedia === 'function' && window.matchMedia('(pointer: coarse)').matches

function focusInitial() {
  // On touch, focus the dialog itself: screen readers still land in it, but no keyboard
  // pops up until the user taps a field.
  const preferred = touchDevice()
    ? panel.value
    : (body.value?.querySelector<HTMLElement>('[data-autofocus]') ??
      body.value?.querySelector<HTMLElement>(FOCUSABLE) ??
      focusables()[0] ??
      panel.value)
  // preventScroll: the panel is still off-screen (translateY 100%) when this runs; letting the
  // browser scroll it into view makes the sheet jump past its resting place.
  preferred?.focus({ preventScroll: true })
}

function onKeydown(e: KeyboardEvent) {
  // Nested dialogs (e.g. ConfirmDialog over a form modal): only the top one reacts.
  if (!isTopModal(stackId)) return
  if (e.key === 'Escape') {
    e.stopPropagation()
    emit('close')
    return
  }
  if (e.key !== 'Tab') return
  const items = focusables()
  if (items.length === 0) {
    e.preventDefault()
    panel.value?.focus()
    return
  }
  const first = items[0]
  const last = items[items.length - 1]
  const active = document.activeElement
  if (e.shiftKey && (active === first || !panel.value?.contains(active))) {
    e.preventDefault()
    last.focus()
  } else if (!e.shiftKey && (active === last || !panel.value?.contains(active))) {
    e.preventDefault()
    first.focus()
  }
}

// --- Swipe down to close (phone bottom sheet) ---------------------------------------------
/** Dragged further than this (or flicked) closes the sheet. */
const CLOSE_DISTANCE = 120
const CLOSE_VELOCITY = 0.5 // px per ms
const SETTLE = 'transform 200ms var(--ease-out)'

const isSheet = () =>
  typeof window.matchMedia === 'function' && window.matchMedia('(width < 48rem)').matches

let drag: {
  x: number
  y: number
  t: number
  dy: number
  /** null until the first move decides: a downward drag (true) or anything else (false). */
  active: boolean | null
  /** Started in the scrollable body: only drags when it is scrolled to the top. */
  fromTop: boolean
} | null = null

function setOffset(dy: number, transition: string) {
  const el = panel.value
  if (!el) return
  el.style.transition = transition
  el.style.transform = dy > 0 ? `translateY(${dy}px)` : ''
  if (backdrop.value) {
    const h = el.offsetHeight || 1
    backdrop.value.style.transition = transition ? 'opacity 200ms' : 'none'
    backdrop.value.style.opacity = dy > 0 ? String(Math.max(0, 1 - dy / h)) : ''
  }
}

function resetOffset() {
  if (panel.value) {
    panel.value.style.transition = ''
    panel.value.style.transform = ''
  }
  if (backdrop.value) {
    backdrop.value.style.transition = ''
    backdrop.value.style.opacity = ''
  }
}

function onTouchStart(e: TouchEvent) {
  drag = null
  if (!isSheet() || !isTopModal(stackId) || e.touches.length !== 1) return
  const target = e.target as HTMLElement
  // Text fields keep their own gestures (selecting, moving the caret).
  if (target.closest('input, textarea, select, [contenteditable="true"]')) return
  const inBody = body.value?.contains(target) ?? false
  const touch = e.touches[0]!
  drag = {
    x: touch.clientX,
    y: touch.clientY,
    t: e.timeStamp,
    dy: 0,
    active: null,
    fromTop: !inBody || (body.value?.scrollTop ?? 0) <= 0,
  }
}

function onTouchMove(e: TouchEvent) {
  if (!drag || drag.active === false) return
  const touch = e.touches[0]!
  const dx = touch.clientX - drag.x
  const dy = touch.clientY - drag.y
  if (drag.active === null) {
    if (Math.abs(dx) < 6 && Math.abs(dy) < 6) return
    drag.active = drag.fromTop && dy > 0 && dy > Math.abs(dx)
    if (!drag.active) return
  }
  e.preventDefault()
  drag.dy = Math.max(0, dy)
  setOffset(drag.dy, '')
}

function onTouchEnd(e: TouchEvent) {
  const d = drag
  drag = null
  if (!d?.active) return
  const velocity = d.dy / Math.max(1, e.timeStamp - d.t)
  if (d.dy > CLOSE_DISTANCE || (velocity > CLOSE_VELOCITY && d.dy > 30)) {
    // Finish the slide from where the finger let go, then close.
    setOffset(panel.value?.offsetHeight ?? window.innerHeight, SETTLE)
    window.setTimeout(() => emit('close'), motionMs(200))
  } else {
    setOffset(0, SETTLE)
  }
}

function activate() {
  resetOffset()
  returnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
  pushModal(stackId)
  document.addEventListener('keydown', onKeydown)
  void nextTick(focusInitial)
}

function deactivate() {
  document.removeEventListener('keydown', onKeydown)
  removeModal(stackId)
  const target = returnFocus
  returnFocus = null
  if (target?.isConnected) void nextTick(() => target.focus())
}

watch(
  () => props.open,
  (open, wasOpen) => {
    if (open) activate()
    else if (wasOpen) deactivate()
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  if (props.open) deactivate()
})

const widths = { sm: 'md:max-w-sm', md: 'md:max-w-lg', lg: 'md:max-w-2xl' }
/** Nested elements animate, so Vue gets the longest durations explicitly (sheet: 360/240 ms). */
const duration = () => ({ enter: motionMs(360), leave: motionMs(240) })
</script>

<template>
  <Teleport to="body">
    <Transition name="modal" :duration="duration()">
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-end justify-center md:items-center md:p-6"
      >
        <div
          ref="backdrop"
          class="modal-backdrop absolute inset-0 bg-bg/60"
          aria-hidden="true"
          @click="emit('close')"
        />
        <div
          ref="panel"
          role="dialog"
          aria-modal="true"
          :aria-labelledby="titleId"
          :aria-describedby="description ? descId : undefined"
          tabindex="-1"
          data-test="modal-panel"
          :class="[
            'modal-panel surface-raised relative flex max-h-[min(92dvh,calc(100dvh-env(safe-area-inset-top)-0.5rem))] w-full flex-col rounded-t-card outline-none md:rounded-card',
            widths[size],
          ]"
          @touchstart="onTouchStart"
          @touchmove="onTouchMove"
          @touchend="onTouchEnd"
          @touchcancel="onTouchEnd"
        >
          <div
            class="mx-auto mt-3 h-1.5 w-10 shrink-0 rounded-full bg-fg-subtle/60 md:hidden"
            aria-hidden="true"
          />
          <header class="flex items-start gap-3 px-5 pt-4 md:px-7 md:pt-7">
            <div class="min-w-0 flex-1">
              <h2 :id="titleId" class="text-xl text-fg">{{ title }}</h2>
              <p v-if="description" :id="descId" class="mt-1 text-sm text-fg-muted">
                {{ description }}
              </p>
            </div>
          </header>
          <div ref="body" class="min-h-0 flex-1 overflow-y-auto px-5 py-5 md:px-7">
            <slot />
          </div>
          <footer
            v-if="$slots.footer"
            class="flex flex-col-reverse gap-3 px-5 pt-1 pb-[max(1.25rem,env(safe-area-inset-bottom))] md:flex-row md:justify-end md:px-7 md:pb-7"
          >
            <slot name="footer" />
          </footer>
          <div v-else class="pb-[env(safe-area-inset-bottom)]" />
          <button
            type="button"
            class="absolute top-3 right-3 grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg md:top-5 md:right-5"
            :aria-label="t('common.close')"
            @click="emit('close')"
          >
            <X :size="20" :stroke-width="1.75" />
          </button>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
/*
 * Backdrop: fades in while its blur grows from 0. Mobile sheet: slides up from 100% (ease-out)
 * and back down. Desktop panel: scale 0.96 → 1 with a spring, leaves faster (160 ms).
 * Reduced motion collapses every duration to 0 (main.css) and `duration()` returns 0.
 */
.modal-leave-active {
  pointer-events: none;
}
.modal-backdrop {
  -webkit-backdrop-filter: blur(8px);
  backdrop-filter: blur(8px);
}
.modal-enter-active .modal-backdrop {
  transition:
    opacity var(--duration-base) var(--ease-out),
    backdrop-filter var(--duration-slow) var(--ease-out),
    -webkit-backdrop-filter var(--duration-slow) var(--ease-out);
}
.modal-leave-active .modal-backdrop {
  transition:
    opacity var(--duration-base) var(--ease-out),
    backdrop-filter var(--duration-base) var(--ease-out),
    -webkit-backdrop-filter var(--duration-base) var(--ease-out);
}
.modal-enter-from .modal-backdrop,
.modal-leave-to .modal-backdrop {
  opacity: 0;
  -webkit-backdrop-filter: blur(0);
  backdrop-filter: blur(0);
}

.modal-enter-active .modal-panel {
  transition: transform var(--duration-slow) var(--ease-out);
}
.modal-leave-active .modal-panel {
  transition: transform var(--duration-base) var(--ease-out);
}
.modal-enter-from .modal-panel,
.modal-leave-to .modal-panel {
  transform: translateY(100%);
}

@media (width >= 48rem) {
  .modal-enter-active .modal-panel {
    transition:
      transform var(--duration-slow) var(--ease-spring),
      opacity var(--duration-base) var(--ease-out);
  }
  .modal-leave-active .modal-panel {
    transition:
      transform var(--duration-fast) var(--ease-out),
      opacity var(--duration-fast) var(--ease-out);
  }
  .modal-leave-active .modal-backdrop {
    transition-duration: var(--duration-fast);
  }
  .modal-enter-from .modal-panel,
  .modal-leave-to .modal-panel {
    transform: scale(0.96);
    opacity: 0;
  }
}
</style>
