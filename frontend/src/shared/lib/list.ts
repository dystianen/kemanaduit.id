/** `" Kopi, makan siang,,kopi "` → `["kopi", "makan siang"]` (trimmed, lowercase, unique). */
export function splitCommaList(s: string): string[] {
  const out: string[] = []
  for (const part of s.split(',')) {
    const v = part.trim().toLowerCase()
    if (v && !out.includes(v)) out.push(v)
  }
  return out
}
