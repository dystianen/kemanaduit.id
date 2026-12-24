import { token } from '@/shared/lib/color'
import { prefersReducedMotion } from '@/shared/lib/motion'

/** Shared look of the dark pill tooltip used by every chart. */
export function tooltipTheme() {
  return {
    backgroundColor: token('color-bg'),
    borderColor: token('color-glass-border'),
    borderWidth: 1,
    titleColor: token('color-fg-muted'),
    bodyColor: token('color-fg'),
    titleFont: { family: token('font-sans'), size: 12, weight: 500 },
    bodyFont: { family: token('font-display'), size: 14, weight: 600 },
    padding: { x: 14, y: 10 },
    cornerRadius: 999,
    displayColors: false,
    caretSize: 0,
  } as const
}

/** Shared chart motion: 700 ms easeOutQuart, data updates tween between values. Off under reduced motion. */
export function chartAnimation<E extends object>(
  extra?: E,
): false | ({ duration: number; easing: 'easeOutQuart' } & E) {
  if (prefersReducedMotion()) return false
  return { duration: 700, easing: 'easeOutQuart', ...(extra as E) }
}
