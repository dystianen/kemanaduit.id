/** Reads a Design System token (`--{name}`) at runtime, so components never hard-code colours. */
export function token(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(`--${name}`).trim()
}

/** `#rrggbb` + alpha → `rgb(r g b / a)` (other formats are returned unchanged). */
export function withAlpha(color: string, alpha: number): string {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(color.trim())
  if (!m) return color
  const [r, g, b] = m.slice(1).map((h) => parseInt(h, 16))
  return `rgb(${r} ${g} ${b} / ${alpha})`
}

const PALETTE = [
  'color-chart-1',
  'color-accent',
  'color-chart-2',
  'color-income',
  'color-expense',
  'color-glow-amber',
  'color-glow-plum',
  'color-fg-muted',
]

/**
 * One colour per item: the category's own `color`, unless an earlier item already uses it
 * (seeded categories all share the DB default) — then the next unused palette token.
 */
export function distinctColors(colors: string[]): string[] {
  const palette = PALETTE.map(token)
  const used = new Set<string>()
  return colors.map((c, i) => {
    const own = c.trim().toLowerCase()
    const color =
      own && !used.has(own)
        ? own
        : (palette.find((p) => !used.has(p.toLowerCase())) ?? palette[i % palette.length])
    used.add(color.toLowerCase())
    return color
  })
}

const HEX = /^#[0-9a-f]{6}$/i

/**
 * Colour for a new category: the first palette token no existing category uses,
 * else the backend's default category colour. `null` when no token is readable.
 */
export function unusedPaletteColor(used: string[]): string | null {
  const taken = new Set(used.map((c) => c.trim().toLowerCase()))
  const hex = (t: string) => {
    const c = token(t).toLowerCase()
    return HEX.test(c) ? c : null
  }
  return PALETTE.map(hex).find((c) => c != null && !taken.has(c)) ?? hex('color-category-default')
}
