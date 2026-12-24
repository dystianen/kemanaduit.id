import { canvasColor, token, withAlpha } from '@/shared/lib/color'
import { prefersReducedMotion } from '@/shared/lib/motion'

/** Shared glass tooltip used by every chart. Colour boxes are small circles. */
export function tooltipTheme() {
  return {
    backgroundColor: canvasColor(token('color-tooltip')),
    borderColor: canvasColor(token('color-glass-border')),
    borderWidth: 1,
    titleColor: canvasColor(token('color-fg-muted')),
    bodyColor: canvasColor(token('color-fg')),
    titleFont: { family: token('font-sans'), size: 12, weight: 500 },
    bodyFont: { family: token('font-display'), size: 13, weight: 600 },
    titleMarginBottom: 6,
    padding: 12,
    cornerRadius: 12,
    caretSize: 0,
    boxPadding: 6,
    boxWidth: 8,
    boxHeight: 8,
    usePointStyle: true,
  } as const
}

/** Tooltip colour box: a filled circle in `color`. */
export function tooltipDot(color: string) {
  return {
    labelColor: () => ({ borderColor: color, backgroundColor: color, borderWidth: 0 }),
    labelPointStyle: () => ({ pointStyle: 'circle' as const, rotation: 0 }),
  }
}

/** Faint horizontal grid lines. */
export function faintGrid(): string {
  return withAlpha(token('color-fg'), 0.06)
}

/** Data updates tween for 500 ms (easeOutQuart). Off under reduced motion. */
export function chartAnimation(): false | { duration: number; easing: 'easeOutQuart' } {
  if (prefersReducedMotion()) return false
  return { duration: 500, easing: 'easeOutQuart' }
}
