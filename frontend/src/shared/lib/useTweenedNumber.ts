import { onScopeDispose, readonly, ref, toValue, watch, type MaybeRefOrGetter, type Ref } from 'vue'
import { easeOutCubic, prefersReducedMotion } from './motion'

/**
 * A number that eases (easeOutCubic, requestAnimationFrame) from its previous value to each new
 * `source` value, starting from 0. Integer frames, exact final value. Jumps immediately under
 * prefers-reduced-motion.
 */
export function useTweenedNumber(
  source: MaybeRefOrGetter<number>,
  ms = 600,
): Readonly<Ref<number>> {
  const value = ref(0)
  let frame = 0

  const stop = () => {
    if (frame) cancelAnimationFrame(frame)
    frame = 0
  }

  watch(
    () => toValue(source),
    (to) => {
      stop()
      const from = value.value
      if (
        from === to ||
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
