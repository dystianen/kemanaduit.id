/** `" Kopi, makan siang,,kopi "` → `["kopi", "makan siang"]` (trimmed, lowercase, unique). */
export function splitCommaList(s: string): string[] {
  const out: string[] = []
  for (const part of s.split(',')) {
    const v = part.trim().toLowerCase()
    if (v && !out.includes(v)) out.push(v)
  }
  return out
}

/** True when any item has more than `max` characters (code points, like Rust's `chars()`). */
export function anyLongerThan(items: string[], max: number): boolean {
  return items.some((v) => [...v].length > max)
}
