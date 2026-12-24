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

export type TrendVariant = 'default' | 'onAccent'

export interface TrendColors {
  /** Cumulative line of the current window. */
  line: string
  /** Fill under the line: a vertical gradient from `fillTop` to `fillBottom`. */
  fillTop: string
  fillBottom: string
  /** Dashed previous-window line. */
  previous: string
  /** Ring around the hovered point (the card surface behind it). */
  pointRing: string
  grid: string
  ticks: string
  crosshair: string
  /** Tooltip colour dots (the tooltip itself is always the dark glass one). */
  dotCurrent: string
  dotPrevious: string
}

/**
 * Colours for the cumulative trend chart. `default` draws on glass (lime line, neutral dashed
 * comparison); `onAccent` draws on the solid lime card (dark ink line, dark low-alpha grid and
 * ticks), while the tooltip stays dark so its dots keep the lime / neutral colours.
 */
export function trendColors(variant: TrendVariant): TrendColors {
  const lime = canvasColor(token('color-chart-1'))
  const neutral = canvasColor(token('color-chart-2'))
  if (variant === 'onAccent') {
    const ink = canvasColor(token('color-on-accent'))
    return {
      line: ink,
      fillTop: withAlpha(ink, 0.08),
      fillBottom: withAlpha(ink, 0),
      previous: withAlpha(ink, 0.35),
      pointRing: canvasColor(token('color-accent')),
      grid: withAlpha(ink, 0.1),
      // 0.7 keeps 11 px tick labels above 4.5:1 on lime.
      ticks: withAlpha(ink, 0.7),
      crosshair: withAlpha(ink, 0.25),
      dotCurrent: lime,
      dotPrevious: neutral,
    }
  }
  return {
    line: lime,
    fillTop: withAlpha(lime, 0.22),
    fillBottom: withAlpha(lime, 0),
    previous: neutral,
    pointRing: canvasColor(token('color-bg')),
    grid: faintGrid(),
    ticks: canvasColor(token('color-fg-subtle')),
    crosshair: canvasColor(token('color-glass-border')),
    dotCurrent: lime,
    dotPrevious: neutral,
  }
}
