import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import PeriodPicker from '@/features/reports/components/PeriodPicker.vue'
import { setLocale } from '@/shared/i18n'

const mountPicker = () =>
  mount(PeriodPicker, {
    props: {
      modelValue: { period: 'month', anchor: '2026-12-24' },
      startDay: 1,
      today: '2026-12-24',
    },
  })

const buttons = (w: ReturnType<typeof mountPicker>) =>
  w.findAll('[role="radiogroup"] button').map((b) => b.text())

describe('PeriodPicker i18n', () => {
  it('renders Indonesian by default', () => {
    const w = mountPicker()
    expect(buttons(w)).toEqual(['Hari', 'Minggu', 'Bulan', 'Tahun'])
    expect(w.text()).toContain('Desember 2026')
    expect(w.find('button[aria-label="Periode sebelumnya"]').exists()).toBe(true)
  })

  it('re-renders in English when the locale switches (no remount)', async () => {
    const w = mountPicker()
    setLocale('en')
    await nextTick()
    expect(buttons(w)).toEqual(['Day', 'Week', 'Month', 'Year'])
    expect(w.text()).toContain('December 2026')
    expect(w.find('[role="radiogroup"]').attributes('aria-label')).toBe('Period type')
    expect(w.find('button[aria-label="Previous period"]').exists()).toBe(true)
  })
})
