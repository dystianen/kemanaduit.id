/**
 * Same split as the server (`domain::splits::shares`): fixed shares first, the rest equally over
 * the people without one (and the payer when `includeMe`); leftover rupiah go to the payer, or to
 * the first equal sharer. Returns null when the shares cannot add up.
 */
export function shares(
  total: number,
  includeMe: boolean,
  fixed: (number | null)[],
): { mine: number; each: number[] } | null {
  if (!fixed.length || !(total > 0)) return null
  if (fixed.some((v) => v != null && !(v > 0))) return null
  const fixedSum = fixed.reduce<number>((s, v) => s + (v ?? 0), 0)
  if (fixedSum > total) return null
  const rest = total - fixedSum
  const open = fixed.filter((v) => v == null).length + (includeMe ? 1 : 0)
  if (open === 0) return rest === 0 ? { mine: 0, each: fixed.map((v) => v ?? 0) } : null
  const per = Math.floor(rest / open)
  const leftover = rest - per * open
  const each = fixed.map((v) => v ?? per)
  let mine = includeMe ? per + leftover : 0
  if (!includeMe) {
    const i = fixed.findIndex((v) => v == null)
    if (i >= 0) each[i]! += leftover
  }
  if (each.some((v) => v <= 0)) return null
  if (includeMe && mine < 0) mine = 0
  return { mine, each }
}
