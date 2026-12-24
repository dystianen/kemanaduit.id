import { describe, expect, it, vi } from 'vitest'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'

describe('useRupiahInput', () => {
  it('keeps only digits, strips leading zeros and inserts thousand separators', () => {
    const r = useRupiahInput()
    r.model.value = '0025000abc'
    expect(r.text.value).toBe('25.000')
    expect(r.value()).toBe(25000)
  })

  it('caps the input at 15 digits', () => {
    const r = useRupiahInput()
    r.model.value = '12345678901234567890'
    expect(r.value()).toBe(123456789012345)
  })

  it('setValue formats a number and empty text parses to null', () => {
    const r = useRupiahInput()
    r.setValue(5000000)
    expect(r.text.value).toBe('5.000.000')
    r.setValue(null)
    expect(r.text.value).toBe('')
    expect(r.value()).toBeNull()
  })

  it('allowNegative keeps a leading minus', () => {
    const r = useRupiahInput({ allowNegative: true })
    r.model.value = '-150000'
    expect(r.text.value).toBe('-150.000')
    expect(r.value()).toBe(-150000)
    r.model.value = '-'
    expect(r.text.value).toBe('-')
    expect(r.value()).toBeNull()
    r.setValue(-2500)
    expect(r.text.value).toBe('-2.500')
  })

  it('without allowNegative a minus is dropped', () => {
    const r = useRupiahInput()
    r.model.value = '-150000'
    expect(r.value()).toBe(150000)
  })

  it('calls onChange whenever the user edits', () => {
    const onChange = vi.fn()
    const r = useRupiahInput({ onChange })
    r.model.value = '1'
    expect(onChange).toHaveBeenCalledTimes(1)
  })
})
