import { onScopeDispose, readonly, ref, toValue, watch, type MaybeRefOrGetter, type Ref } from 'vue'
import { easeOutCubic, prefersReducedMotion } from './motion'

/**
 * The count-up from 0 is an opening flourish: it plays only for numbers that first appear within
 * INTRO_WINDOW_MS of the first one (one page load), so revisiting a page shows its numbers
 * straight away. Real changes (a new transaction, another month) still ease.
 */
const INTRO_WINDOW_MS = 1500
let introEndsAt: number | null = null

function introAllowed(): boolean {
  const now = Date.now()
  introEndsAt ??= now + INTRO_WINDOW_MS
  return now <= introEndsAt
}

/** Test hook: start a fresh "page load". */
export function resetTweenIntro() {
  introEndsAt = null
}

/**
 * A number that eases (easeOutCubic, requestAnimationFrame) from its previous value to each new
 * `source` value. The first value counts up from 0 only during the intro (see above); otherwise it
 * appears directly. Integer frames, exact final value. Jumps immediately under
 * prefers-reduced-motion.
 */
export function useTweenedNumber(
  source: MaybeRefOrGetter<number>,
  ms = 600,
): Readonly<Ref<number>> {
  const value = ref(0)
  let frame = 0
  // Until a real number has been shown, the "previous value" 0 is just a placeholder.
  let shown = false

  const stop = () => {
    if (frame) cancelAnimationFrame(frame)
    frame = 0
  }

  watch(
    () => toValue(source),
    (to) => {
      stop()
      const from = value.value
      const first = !shown
      if (to !== 0) shown = true
      if (
        from === to ||
        (first && !introAllowed()) ||
        ms <= 0 ||
        prefersReducedMotion() ||
        typeof requestAnimationFrame !== 'function'
      ) {
        value.value = to
        return
      }
      let start: number | null = null
      const step = (now: number) => {
        start ??= now
        const t = Math.min(1, (now - start) / ms)
        value.value = t >= 1 ? to : Math.round(from + (to - from) * easeOutCubic(t))
        frame = t < 1 ? requestAnimationFrame(step) : 0
      }
      frame = requestAnimationFrame(step)
    },
    { immediate: true },
  )

  onScopeDispose(stop)
  return readonly(value)
}
