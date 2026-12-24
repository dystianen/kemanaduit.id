const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des']

/** `Rp18.000`, `Rp0`, `-Rp5.000` — identical to the backend's `format_rupiah`. */
export function formatRupiah(n: number): string {
  const digits = Math.abs(Math.trunc(n))
    .toString()
    .replace(/\B(?=(\d{3})+(?!\d))/g, '.')
  return `${n < 0 ? '-' : ''}Rp${digits}`
}

/** `"2026-12-24"` or an RFC3339 timestamp → `"24 Des 2026"` (timestamps use the local date). */
export function formatDate(iso: string): string {
  const dateOnly = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso)
  const [y, m, d] = dateOnly
    ? [Number(dateOnly[1]), Number(dateOnly[2]), Number(dateOnly[3])]
    : (() => {
        const t = new Date(iso)
        return [t.getFullYear(), t.getMonth() + 1, t.getDate()]
      })()
  if (!Number.isFinite(y) || !Number.isFinite(m) || !Number.isFinite(d)) return iso
  return `${d} ${MONTHS[m - 1]} ${y}`
}

/** User-typed rupiah amount (`"25.000"`, `"Rp 25.000"`) → 25000; anything else → null. */
export function parseRupiahInput(s: string): number | null {
  const cleaned = s.replace(/^\s*Rp/i, '').replace(/[\s.]/g, '')
  if (!/^\d+$/.test(cleaned)) return null
  const n = Number(cleaned)
  return Number.isSafeInteger(n) ? n : null
}
