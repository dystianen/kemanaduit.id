import { token } from '@/shared/lib/color'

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
