import { describe, expect, it } from 'vitest'
import { splitCommaList } from '@/shared/lib/list'

describe('splitCommaList', () => {
  it('trims, lowercases, drops empties and duplicates', () => {
    expect(splitCommaList(' Kopi, makan siang,,kopi ')).toEqual(['kopi', 'makan siang'])
    expect(splitCommaList('  ')).toEqual([])
  })
})
