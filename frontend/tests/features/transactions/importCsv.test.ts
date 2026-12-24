import { describe, expect, it } from 'vitest'
import {
  detectColumns,
  parseAmount,
  parseCsv,
  parseDate,
  toRows,
} from '@/features/transactions/import/csv'

describe('import csv', () => {
  it('parses amounts in both styles', () => {
    expect(parseAmount('1,234,567.00')).toBe(1234567)
    expect(parseAmount('1.234.567,00')).toBe(1234567)
    expect(parseAmount('Rp 50.000')).toBe(50000)
    expect(parseAmount('-50.000')).toBe(-50000)
    expect(parseAmount('(25.500)')).toBe(-25500)
    expect(parseAmount('50,000.00 DB')).toBe(-50000)
    expect(parseAmount('25000 CR')).toBe(25000)
    expect(parseAmount('12,5')).toBe(13)
    expect(parseAmount('abc')).toBeNull()
    expect(parseAmount('')).toBeNull()
  })

  it('parses day-first dates', () => {
    expect(parseDate('24/12/2026', 2026)).toBe('2026-12-24')
    expect(parseDate("'24/12", 2026)).toBe('2026-12-24')
    expect(parseDate('2026-12-24 10:22:01', 2026)).toBe('2026-12-24')
    expect(parseDate('24-12-26', 2026)).toBe('2026-12-24')
    expect(parseDate('24 Des 2026', 2026)).toBe('2026-12-24')
    expect(parseDate('24-Dec-2026', 2026)).toBe('2026-12-24')
    expect(parseDate('31/02/2026', 2026)).toBeNull()
    expect(parseDate('PEND', 2026)).toBeNull()
  })

  it('reads a KlikBCA export (info lines, DB/CR column, no year)', () => {
    const text = [
      'No. rekening : ,1234567890',
      'Nama : ,ANI',
      'Tanggal Transaksi,Keterangan,Cabang,Jumlah,,Saldo',
      '\'20/12,TRSF E-BANKING DB 2012/FTSCY/WS95051 GOJEK,0000,"25,000.00",DB,"975,000.00"',
      '\'21/12,TRSF E-BANKING CR GAJI,0000,"8,000,000.00",CR,"8,975,000.00"',
      'Saldo Awal,,,,,"1,000,000.00"',
    ].join('\n')
    const rows = parseCsv(text)
    const map = detectColumns(rows)
    expect(map).toMatchObject({ header: 2, date: 0, description: 1, amount: 3, type: 4 })
    expect(toRows(rows, map!, 2026)).toEqual([
      {
        date: '2026-12-20',
        description: 'TRSF E-BANKING DB 2012/FTSCY/WS95051 GOJEK',
        amount: -25000,
      },
      { date: '2026-12-21', description: 'TRSF E-BANKING CR GAJI', amount: 8000000 },
    ])
  })

  it('reads debit/credit columns with ; separators', () => {
    const text =
      'Tanggal;Keterangan;Debit;Kredit;Saldo\n24/12/2026;Belanja Indomaret;45.000;;955.000\n25/12/2026;Refund;;10.000;965.000\n'
    const rows = parseCsv(text)
    const map = detectColumns(rows)
    expect(map).toMatchObject({ debit: 2, credit: 3, amount: null })
    expect(toRows(rows, map!, 2026)).toEqual([
      { date: '2026-12-24', description: 'Belanja Indomaret', amount: -45000 },
      { date: '2026-12-25', description: 'Refund', amount: 10000 },
    ])
  })

  it('returns null without a date column', () => {
    expect(detectColumns(parseCsv('a,b\n1,2'))).toBeNull()
  })
})
