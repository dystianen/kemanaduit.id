/** True when the user asked the OS for reduced motion (false where matchMedia is unavailable). */
export function prefersReducedMotion(): boolean {
  return (
    typeof window !== 'undefined' &&
    !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  )
}

/** `ms`, or 0 under reduced motion. */
export function motionMs(ms: number): number {
  return prefersReducedMotion() ? 0 : ms
}

export const easeOutCubic = (t: number): number => 1 - (1 - t) ** 3
