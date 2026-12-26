import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { compactRupiah } from '@/features/reports/lib/series'
import PrivacyCard from '@/features/settings/components/PrivacyCard.vue'
import { formatRupiah, formatRupiahExact } from '@/shared/lib/format'
import {
  amountsHidden,
  hideOnOpen,
  reloadPrivacy,
  setAmountsHidden,
  setHideOnOpen,
} from '@/shared/lib/privacy'
import AnimatedAmount from '@/shared/ui/AnimatedAmount.vue'
import HideAmountsButton from '@/shared/ui/HideAmountsButton.vue'

describe('hide amounts', () => {
  beforeEach(() => {
    localStorage.clear()
    reloadPrivacy()
  })
  afterEach(() => {
    localStorage.clear()
    reloadPrivacy()
  })

  it('masks displayed amounts, sign included, but never the exact formatter', () => {
    expect(formatRupiah(-5000)).toBe('-Rp5.000')
    setAmountsHidden(true)
    expect(formatRupiah(12_500_000)).toBe('Rp•••••')
    expect(formatRupiah(-5000)).toBe('Rp•••••')
    expect(formatRupiahExact(12_500_000)).toBe('Rp12.500.000')
    expect(compactRupiah(1_200_000, 'id')).toBe('•••••')
    expect(compactRupiah(0, 'id')).toBe('0')
  })

  it('the eye button toggles every amount on screen and remembers it', async () => {
    const amount = mount(AnimatedAmount, { props: { value: 0 } })
    await amount.setProps({ value: 0 })
    const button = mount(HideAmountsButton)
    expect(amount.text()).toContain('Rp0')
    expect(button.attributes('aria-pressed')).toBe('false')

    await button.trigger('click')
    expect(amountsHidden.value).toBe(true)
    expect(button.attributes('aria-pressed')).toBe('true')
    expect(amount.text()).not.toContain('Rp0')
    expect(amount.text()).toContain('Rp•••••')
    expect(localStorage.getItem('kd:amounts-hidden')).toBe('1')

    await button.trigger('click')
    expect(amount.text()).toContain('Rp0')
    expect(localStorage.getItem('kd:amounts-hidden')).toBeNull()
  })

  it('"always hide when the app opens" wins over the last choice', () => {
    setHideOnOpen(true)
    setAmountsHidden(false)
    reloadPrivacy()
    expect(hideOnOpen.value).toBe(true)
    expect(amountsHidden.value).toBe(true)

    setHideOnOpen(false)
    setAmountsHidden(false)
    reloadPrivacy()
    expect(amountsHidden.value).toBe(false)
  })

  it('settings card switches', async () => {
    const w = mount(PrivacyCard)
    await w.find('[data-test="privacy-on-open"]').trigger('click')
    expect(hideOnOpen.value).toBe(true)
    expect(amountsHidden.value).toBe(true)
    expect(w.find('[data-test="privacy-now"]').attributes('aria-checked')).toBe('true')
    await w.find('[data-test="privacy-now"]').trigger('click')
    expect(amountsHidden.value).toBe(false)
  })
})
