import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import StatCard from '@/shared/ui/StatCard.vue'

describe('StatCard', () => {
  it('defaults to a glass tile with the accent strip', () => {
    const w = mount(StatCard, { props: { label: 'Pengeluaran', value: '12', strip: 'expense' } })
    const card = w.get('[data-test="stat-card"]')
    expect(card.attributes('data-tone')).toBe('glass')
    expect(card.classes()).toContain('bg-glass')
    expect(card.classes()).toContain('text-fg')
    expect(w.get('[data-test="stat-strip"]').classes()).toContain('bg-expense')
  })

  it.each([
    ['lime', 'bg-accent'],
    ['cyan', 'bg-accent-2'],
  ] as const)('%s tone is a solid tile with dark text and no strip', (tone, bg) => {
    const w = mount(StatCard, { props: { label: 'Pemasukan', value: '1', tone, strip: 'income' } })
    const card = w.get('[data-test="stat-card"]')
    expect(card.attributes('data-tone')).toBe(tone)
    expect(card.classes()).toContain(bg)
    expect(card.classes()).toContain('text-on-accent')
    expect(card.classes()).not.toContain('bg-glass')
    expect(w.find('[data-test="stat-strip"]').exists()).toBe(false)
    expect(w.text()).toContain('Pemasukan')
  })
})
