import { afterEach, describe, expect, it } from 'vitest'
import { distinctColors, withAlpha } from '@/features/reports/components/chartTheme'

const root = document.documentElement.style

describe('chartTheme', () => {
  afterEach(() => (root.cssText = ''))

  it('keeps distinct category colours and replaces duplicates with palette tokens', () => {
    root.setProperty('--color-chart-1', '#e8f25c')
    root.setProperty('--color-accent', '#ff7a1a')
    root.setProperty('--color-chart-2', '#f3ebc4')
    expect(distinctColors(['#94a3b8', '#94a3b8', '#FF7A1A', '#94a3b8'])).toEqual([
      '#94a3b8',
      '#e8f25c',
      '#ff7a1a',
      // chart-1 and accent are already taken, so the next free token is chart-2.
      '#f3ebc4',
    ])
  })

  it('withAlpha converts hex tokens and leaves other colours alone', () => {
    expect(withAlpha('#e8f25c', 0.5)).toBe('rgb(232 242 92 / 0.5)')
    expect(withAlpha('rgb(1 2 3)', 0.5)).toBe('rgb(1 2 3)')
  })
})
