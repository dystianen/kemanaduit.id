import { onBeforeUnmount, ref, watch, type Ref } from 'vue'

/** Pull distance (px) at which releasing triggers a refresh. */
export const PULL_TRIGGER = 72
/** Furthest the content follows the finger (px). */
export const PULL_MAX = 112
/** Where the content rests while refreshing (px). */
export const PULL_HOLD = 56

/** Rubber-band resistance: the content moves less than the finger, more so the further it goes. */
export function pullDistance(dy: number): number {
  if (dy <= 0) return 0
  return Math.min(PULL_MAX, PULL_MAX * (1 - Math.exp(-dy / (PULL_MAX * 1.6))))
}

/**
 * Pull-to-refresh for a custom scroll container (the dashboard scrolls inside #app-scroll, and
 * installed PWAs have no browser pull-to-refresh). Touch only: a downward drag that starts at
 * the very top follows the finger with resistance; releasing past PULL_TRIGGER calls `onRefresh`
 * and holds at PULL_HOLD until it settles.
 */
export function usePullToRefresh(el: Ref<HTMLElement | null>, onRefresh: () => Promise<unknown>) {
  const distance = ref(0)
  const refreshing = ref(false)
  const dragging = ref(false)

  let startY: number | null = null
  let armed = false

  function onStart(e: TouchEvent) {
    const node = el.value
    const touch = e.touches[0]
    if (!node || !touch || refreshing.value || e.touches.length > 1) return
    startY = node.scrollTop <= 0 ? touch.clientY : null
    armed = false
  }

  function onMove(e: TouchEvent) {
    const node = el.value
    const touch = e.touches[0]
    if (startY === null || !node || !touch) return
    const dy = touch.clientY - startY
    if (dy <= 0 || node.scrollTop > 0) {
      // Scrolling up, or the container scrolled: hand control back to native scrolling.
      if (dragging.value) distance.value = 0
      dragging.value = false
      if (node.scrollTop > 0) startY = null
      return
    }
    // Pulling down at the top: we own the gesture (stops the native overscroll bounce).
    if (e.cancelable) e.preventDefault()
    dragging.value = true
    distance.value = pullDistance(dy)
    const nowArmed = distance.value >= PULL_TRIGGER
    if (nowArmed && !armed) navigator.vibrate?.(8)
    armed = nowArmed
  }

  async function onEnd() {
    if (startY === null) return
    startY = null
    dragging.value = false
    if (!armed) {
      distance.value = 0
      return
    }
    armed = false
    refreshing.value = true
    distance.value = PULL_HOLD
    const minSpin = new Promise((r) => setTimeout(r, 600))
    try {
      await Promise.all([onRefresh(), minSpin])
    } finally {
      refreshing.value = false
      distance.value = 0
    }
  }

  const coarse = typeof window !== 'undefined' && !!window.matchMedia?.('(pointer: coarse)').matches

  let bound: HTMLElement | null = null
  function unbind() {
    if (!bound) return
    bound.removeEventListener('touchstart', onStart)
    bound.removeEventListener('touchmove', onMove)
    bound.removeEventListener('touchend', onEnd)
    bound.removeEventListener('touchcancel', onEnd)
    bound = null
  }
  watch(
    el,
    (node) => {
      unbind()
      if (!node || !coarse) return
      node.addEventListener('touchstart', onStart, { passive: true })
      node.addEventListener('touchmove', onMove, { passive: false })
      node.addEventListener('touchend', onEnd)
      node.addEventListener('touchcancel', onEnd)
      bound = node
    },
    { immediate: true },
  )
  onBeforeUnmount(unbind)

  return { distance, refreshing, dragging }
}
