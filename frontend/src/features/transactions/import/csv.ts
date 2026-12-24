/**
 * Bank statement CSVs (KlikBCA, Livin' Mandiri, BRImo, BNI, Jenius, e-wallet exports …):
 * parsing, column detection and row conversion. Pure functions; the server only
 * receives `{date, description, amount}` rows.
 */

export interface RawRow {
  /** `YYYY-MM-DD` */
  date: string
  description: string
  /** Signed rupiah: negative = money out. */
  amount: number
}

export interface Mapping {
  /** Index of the header row (data starts after it). */
  header: number
  date: number
  description: number
  /** One signed/plain amount column … */
  amount: number | null
  /** … or separate debit / credit columns. */
  debit: number | null
  credit: number | null
  /** Optional DB/CR marker column (used with `amount`). */
  type: number | null
}

/** Splits CSV text into rows; detects `,` `;` or tab and handles quotes. */
export function parseCsv(text: string): string[][] {
  const clean = text.replace(/^\uFEFF/, '')
  const firstLines = clean.split(/\r?\n/).slice(0, 20).join('\n')
  const count = (c: string) => firstLines.split(c).length - 1
  const delim = [',', ';', '\t'].reduce((best, c) => (count(c) > count(best) ? c : best), ',')
  const rows: string[][] = []
  let row: string[] = []
  let cell = ''
  let quoted = false
  for (let i = 0; i < clean.length; i++) {
    const ch = clean[i]
    if (quoted) {
      if (ch === '"') {
        if (clean[i + 1] === '"') {
          cell += '"'
          i++
        } else quoted = false
      } else cell += ch
    } else if (ch === '"') quoted = true
    else if (ch === delim) {
      row.push(cell)
      cell = ''
    } else if (ch === '\n' || ch === '\r') {
      if (ch === '\r' && clean[i + 1] === '\n') i++
      row.push(cell)
      rows.push(row)
      row = []
      cell = ''
    } else cell += ch
  }
  if (cell !== '' || row.length) {
    row.push(cell)
    rows.push(row)
  }
  return rows.map((r) => r.map((c) => c.trim())).filter((r) => r.some((c) => c !== ''))
}

const MONTHS: Record<string, number> = {
  jan: 1,
  feb: 2,
  mar: 3,
  apr: 4,
  mei: 5,
  may: 5,
  jun: 6,
  jul: 7,
  agu: 8,
  agt: 8,
  aug: 8,
  sep: 9,
  okt: 10,
  oct: 10,
  nov: 11,
  des: 12,
  dec: 12,
}

const pad = (n: number) => String(n).padStart(2, '0')
function iso(y: number, m: number, d: number): string | null {
  if (y < 100) y += 2000
  const dt = new Date(Date.UTC(y, m - 1, d))
  if (dt.getUTCFullYear() !== y || dt.getUTCMonth() !== m - 1 || dt.getUTCDate() !== d) return null
  return `${y}-${pad(m)}-${pad(d)}`
}

/**
 * Day-first dates: `24/12/2026`, `24-12-26`, `2026-12-24`, `24 Des 2026`, `24-Dec-2026`,
 * and `24/12` without a year (KlikBCA), which takes `year`. A time part is ignored.
 */
export function parseDate(raw: string, year: number): string | null {
  const s =
    raw
      .replace(/^'/, '')
      .trim()
      .split(/[ T](?=\d{1,2}:\d{2})/)[0]
      ?.trim() ?? ''
  let m = s.match(/^(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})$/)
  if (m) return iso(+m[1]!, +m[2]!, +m[3]!)
  m = s.match(/^(\d{1,2})[-/.](\d{1,2})[-/.](\d{2,4})$/)
  if (m) return iso(+m[3]!, +m[2]!, +m[1]!)
  m = s.match(/^(\d{1,2})[-/.](\d{1,2})$/)
  if (m) return iso(year, +m[2]!, +m[1]!)
  m = s.match(/^(\d{1,2})[-\s/]([A-Za-z]{3})[A-Za-z]*[-\s/,]+(\d{2,4})$/)
  if (m) {
    const mon = MONTHS[m[2]!.toLowerCase()]
    return mon ? iso(+m[3]!, mon, +m[1]!) : null
  }
  return null
}

/**
 * Rupiah amounts in either style: `1,234,567.00`, `1.234.567,00`, `Rp 50.000`, `-50.000`,
 * `(50.000)`, `50,000.00 DB`, `25000 CR`. DB/`-`/parentheses → negative. Rounded.
 */
export function parseAmount(raw: string): number | null {
  let s = raw.trim()
  if (!s) return null
  let sign = 1
  if (/\b(DB|D|DR|DEBIT)\s*$/i.test(s)) sign = -1
  s = s.replace(/\b(DB|CR|D|K|DR|DEBIT|KREDIT|CREDIT)\s*$/i, '').trim()
  if (/^\(.*\)$/.test(s)) {
    sign = -1
    s = s.slice(1, -1)
  }
  s = s.replace(/rp\.?/i, '').replace(/\s/g, '')
  if (s.startsWith('-')) {
    sign = -sign
    s = s.slice(1)
  } else if (s.startsWith('+')) s = s.slice(1)
  if (!/^[\d.,]+$/.test(s) || !/\d/.test(s)) return null
  const lastDot = s.lastIndexOf('.')
  const lastComma = s.lastIndexOf(',')
  let normalized: string
  if (lastDot >= 0 && lastComma >= 0) {
    const dec = lastDot > lastComma ? '.' : ','
    const thou = dec === '.' ? ',' : '.'
    normalized = s.split(thou).join('').replace(dec, '.')
  } else {
    const sep = lastDot >= 0 ? '.' : lastComma >= 0 ? ',' : null
    if (!sep) normalized = s
    else {
      const parts = s.split(sep)
      const tail = parts[parts.length - 1]!
      // One separator followed by 1–2 digits is a decimal point; otherwise thousands.
      normalized = parts.length === 2 && tail.length <= 2 ? `${parts[0]}.${tail}` : parts.join('')
    }
  }
  const v = Number(normalized)
  if (!Number.isFinite(v)) return null
  return sign * Math.round(v)
}

const HEADS = {
  date: /^(tanggal|tgl|date|trans(action)?\.? ?date|tanggal transaksi|posting date|waktu)/i,
  description:
    /(keterangan|deskripsi|description|uraian|remarks?|detail|narasi|berita|transaksi$)/i,
  debit: /^(debit|debet|db|mutasi debit|keluar|uang keluar|pengeluaran|withdrawal)/i,
  credit: /^(kredit|credit|cr|mutasi kredit|masuk|uang masuk|pemasukan|deposit)/i,
  amount: /^(jumlah|amount|nominal|mutasi|nilai|total)/i,
  type: /^(db\/cr|d\/k|cr\/db|tipe|type|jenis)$/i,
}

/** Finds the header row and the columns; null when no date + amount columns are found. */
export function detectColumns(rows: string[][]): Mapping | null {
  for (let h = 0; h < Math.min(rows.length, 30); h++) {
    const cells = rows[h]!
    const find = (re: RegExp, skip: number[] = []) =>
      cells.findIndex((c, i) => !skip.includes(i) && re.test(c.trim()))
    const date = find(HEADS.date)
    if (date < 0) continue
    const debit = find(HEADS.debit, [date])
    const credit = find(HEADS.credit, [date, debit])
    const amount = find(HEADS.amount, [date, debit, credit])
    const type = find(HEADS.type, [date, debit, credit, amount])
    let description = find(HEADS.description, [date, debit, credit, amount, type])
    if (description < 0)
      description = cells.findIndex((_, i) => ![date, debit, credit, amount, type].includes(i))
    const split = debit >= 0 && credit >= 0
    if (!split && amount < 0) continue
    return {
      header: h,
      date,
      description,
      amount: split ? null : amount,
      debit: split ? debit : null,
      credit: split ? credit : null,
      type: type >= 0 ? type : guessTypeColumn(rows, h, amount),
    }
  }
  return null
}

/** KlikBCA puts DB/CR in an unnamed column right after the amount. */
function guessTypeColumn(rows: string[][], header: number, amount: number): number | null {
  if (amount < 0) return null
  const col = amount + 1
  const sample = rows.slice(header + 1, header + 20).map((r) => (r[col] ?? '').trim().toUpperCase())
  return sample.length &&
    sample.every((v) => v === '' || v === 'DB' || v === 'CR') &&
    sample.some((v) => v !== '')
    ? col
    : null
}

/** Rows after the header turned into signed amounts; unreadable rows are skipped. */
export function toRows(rows: string[][], map: Mapping, year: number): RawRow[] {
  const out: RawRow[] = []
  for (const r of rows.slice(map.header + 1)) {
    const date = parseDate(r[map.date] ?? '', year)
    if (!date) continue
    let amount: number | null = null
    if (map.amount != null) {
      amount = parseAmount(r[map.amount] ?? '')
      const marker = map.type != null ? (r[map.type] ?? '').trim().toUpperCase() : ''
      if (amount != null && (marker === 'DB' || marker === 'D' || marker === 'DEBIT'))
        amount = -Math.abs(amount)
      if (amount != null && (marker === 'CR' || marker === 'K' || marker === 'KREDIT'))
        amount = Math.abs(amount)
    } else {
      const d = parseAmount(r[map.debit ?? -1] ?? '')
      const c = parseAmount(r[map.credit ?? -1] ?? '')
      if (d) amount = -Math.abs(d)
      else if (c) amount = Math.abs(c)
    }
    if (!amount) continue
    const description = (r[map.description] ?? '').replace(/\s+/g, ' ').trim()
    out.push({ date, description: description || '-', amount })
  }
  return out
}
