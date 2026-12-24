/**
 * Last-resort values for the Design System tokens read by charts. `token()` uses them when the
 * computed style is empty (e.g. stale CSS during HMR, or a test DOM without the stylesheet), so a
 * chart never paints with an empty colour (which canvas renders as black). Keep in sync with
 * `src/styles/main.css`.
 */
const FALLBACK: Record<string, string> = {
  'color-bg': '#161617',
  'color-fg': '#f4f4f2',
  'color-fg-muted': 'rgb(244 244 242 / 0.64)',
  'color-fg-subtle': 'rgb(244 244 242 / 0.6)',
  'color-glass-border': 'rgb(255 255 255 / 0.08)',
  'color-tooltip': 'rgb(24 24 26 / 0.94)',
  'color-accent': '#d4f75c',
  'color-accent-2': '#5ce6e6',
  'color-on-accent': '#121212',
  'color-income': '#c9ee5b',
  'color-expense': '#ff8a7a',
  'color-chart-1': '#d4f75c',
  'color-chart-2': 'rgb(244 244 242 / 0.45)',
  'color-category-default': '#9e9ea3',
  'color-category-seed': '#94a3b8',
  'color-cat-1': '#d4f75c',
  'color-cat-2': '#5ce6e6',
  'color-cat-3': '#c9b8ff',
  'color-cat-4': '#ff9b85',
  'color-cat-5': '#e9d8a6',
  'color-cat-6': '#8ef0c0',
  'color-cat-7': '#ff9fc8',
  'color-cat-8': '#cfcfd4',
  'font-sans': "'Plus Jakarta Sans', ui-sans-serif, system-ui, sans-serif",
  'font-display': "'Sora', ui-sans-serif, system-ui, sans-serif",
}

/**
 * Reads a Design System token (`--{name}`) at runtime, so components never hard-code colours.
 * Falls back to the built-in constant when the stylesheet value is missing.
 */
export function token(name: string): string {
  const value =
    typeof document === 'undefined'
      ? ''
      : getComputedStyle(document.documentElement).getPropertyValue(`--${name}`).trim()
  return value || FALLBACK[name] || ''
}

/** Parses `#rgb`, `#rrggbb`, `rgb(r g b / a)` and `rgb[a](r, g, b[, a])` into channels. */
function parse(color: string): [number, number, number, number] | null {
  const c = color.trim()
  const hex = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(c)
  if (hex) {
    const h = hex[1].length === 3 ? [...hex[1]].map((x) => x + x).join('') : hex[1]
    return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)).concat(1) as [
      number,
      number,
      number,
      number,
    ]
  }
  const fn = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)\s*(?:[,/]\s*([\d.]+%?))?\s*\)$/i.exec(
    c,
  )
  if (!fn) return null
  const a = fn[4] == null ? 1 : fn[4].endsWith('%') ? parseFloat(fn[4]) / 100 : Number(fn[4])
  return [Number(fn[1]), Number(fn[2]), Number(fn[3]), a]
}

/**
 * Any hex / `rgb()` colour with the given alpha → `rgba(r, g, b, a)`, the most widely accepted
 * canvas syntax. Unparseable input is returned unchanged; an empty one becomes transparent.
 */
export function withAlpha(color: string, alpha: number): string {
  const p = parse(color)
  if (!p) return color.trim() || 'rgba(0, 0, 0, 0)'
  return `rgba(${p[0]}, ${p[1]}, ${p[2]}, ${alpha})`
}

/** A token colour normalised to `rgba(r, g, b, a)` for canvas (keeps its own alpha). */
export function canvasColor(color: string): string {
  const p = parse(color)
  return p ? withAlpha(color, p[3]) : color.trim() || 'rgba(0, 0, 0, 0)'
}

/** Category palette tokens, in assignment order (neighbours contrast). */
const PALETTE = [
  'color-cat-1',
  'color-cat-2',
  'color-cat-3',
  'color-cat-4',
  'color-cat-5',
  'color-cat-6',
  'color-cat-7',
  'color-cat-8',
]

const norm = (c: string) => c.trim().toLowerCase()

/**
 * One colour per item. A category keeps its own `color` when the user set one (the backend's
 * seed colour counts as unset) and no earlier item already uses it. Every other item gets the
 * next palette colour in order, skipping colours any user-set category uses. With 8 or fewer
 * items no two items share a colour.
 */
export function distinctColors(colors: string[]): string[] {
  const palette = PALETTE.map((t) => norm(token(t)))
  const seed = norm(token('color-category-seed'))
  const own = colors.map((c) => {
    const n = norm(c)
    return n && n !== seed ? n : null
  })
  const reserved = new Set(own.filter((c): c is string => c != null))
  const used = new Set<string>()
  return own.map((c, i) => {
    let color: string
    if (c && !used.has(c)) color = c
    else
      color =
        palette.find((p) => !used.has(p) && !reserved.has(p)) ??
        palette.find((p) => !used.has(p)) ??
        palette[i % palette.length]
    used.add(color)
    return color
  })
}

const HEX = /^#[0-9a-f]{6}$/i

/**
 * Colour for a new category: the first palette token no existing category uses,
 * else the backend's default category colour. `null` when no token is readable.
 */
export function unusedPaletteColor(used: string[]): string | null {
  const taken = new Set(used.map(norm))
  const hex = (t: string) => {
    const c = norm(token(t))
    return HEX.test(c) ? c : null
  }
  return PALETTE.map(hex).find((c) => c != null && !taken.has(c)) ?? hex('color-category-default')
}
