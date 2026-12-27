import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { formatRupiahShort } from '@/shared/lib/format'
import { reloadPrivacy, setAmountsHidden } from '@/shared/lib/privacy'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'

describe('formatRupiahShort', () => {
  afterEach(() => {
    localStorage.clear()
    reloadPrivacy()
  })

  it('keeps amounts under a million exact', () => {
    expect(formatRupiahShort(0, 'id')).toBe('Rp0')
    expect(formatRupiahShort(850_000, 'id')).toBe('Rp850.000')
    expect(formatRupiahShort(-999_999, 'id')).toBe('-Rp999.999')
  })

  it('shortens to jt, M and T with at most two decimals', () => {
    expect(formatRupiahShort(1_000_000, 'id')).toBe('Rp1 jt')
    expect(formatRupiahShort(3_282_500, 'id')).toBe('Rp3,28 jt')
    expect(formatRupiahShort(11_119_000, 'id')).toBe('Rp11,12 jt')
    expect(formatRupiahShort(7_500_000, 'id')).toBe('Rp7,5 jt')
    expect(formatRupiahShort(250_000_000, 'id')).toBe('Rp250 jt')
    expect(formatRupiahShort(1_500_000_000, 'id')).toBe('Rp1,5 M')
    expect(formatRupiahShort(2_000_000_000_000, 'id')).toBe('Rp2 T')
    expect(formatRupiahShort(-4_250_000, 'id')).toBe('-Rp4,25 jt')
    // Rounding up to 1000 of a unit moves to the next unit.
    expect(formatRupiahShort(999_999_999, 'id')).toBe('Rp1 M')
  })

  it('uses M/B/T in English', () => {
    expect(formatRupiahShort(11_119_000, 'en')).toBe('Rp11.12M')
    expect(formatRupiahShort(1_500_000_000, 'en')).toBe('Rp1.5B')
    expect(formatRupiahShort(3_000_000_000_000, 'en')).toBe('Rp3T')
  })

  it('is hidden with the other amounts', () => {
    setAmountsHidden(true)
    expect(formatRupiahShort(11_119_000, 'id')).toBe('Rp•••••')
  })

  it('summary figures show the short form, with the exact amount for hover and screen readers', async () => {
    const w = mount(AnimatedAmount, { props: { value: 0 } })
    await w.setProps({ value: 0 })
    const big = mount(AnimatedAmount, { props: { value: 11_119_000, ms: 0 } })
    const shown = big.find('[aria-hidden="true"]')
    expect(shown.text()).toBe('Rp11,12 jt')
    expect(shown.attributes('title')).toBe('Rp11.119.000')
    expect(big.find('.sr-only').text()).toBe('Rp11.119.000')
    const exact = mount(AnimatedAmount, { props: { value: 11_119_000, ms: 0, short: false } })
    expect(exact.find('[aria-hidden="true"]').text()).toBe('Rp11.119.000')
    expect(w.find('[aria-hidden="true"]').attributes('title')).toBeUndefined()
  })
})
