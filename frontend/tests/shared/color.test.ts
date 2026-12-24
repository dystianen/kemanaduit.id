import { afterEach, describe, expect, it } from 'vitest'
import { distinctColors, unusedPaletteColor, withAlpha } from '@/shared/lib/color'

const root = document.documentElement.style

describe('color', () => {
  afterEach(() => (root.cssText = ''))

  it('keeps distinct category colours and replaces duplicates with palette tokens', () => {
    root.setProperty('--color-chart-1', '#8fd3ff')
    root.setProperty('--color-aurora-1', '#3ddbb3')
    root.setProperty('--color-chart-2', '#b9aeff')
    expect(distinctColors(['#94a3b8', '#94a3b8', '#3DDBB3', '#94a3b8'])).toEqual([
      '#94a3b8',
      '#8fd3ff',
      '#3ddbb3',
      // chart-1 and aurora-1 are already taken, so the next free token is chart-2.
      '#b9aeff',
    ])
  })

  it('replaces the backend seed colour with a palette token, even the first time', () => {
    root.setProperty('--color-category-seed', '#94a3b8')
    root.setProperty('--color-chart-1', '#8fd3ff')
    root.setProperty('--color-aurora-1', '#3ddbb3')
    expect(distinctColors(['#94a3b8', '#94A3B8', '#ff8fa3'])).toEqual([
      '#8fd3ff',
      '#3ddbb3',
      '#ff8fa3',
    ])
  })

  it('withAlpha converts hex tokens and leaves other colours alone', () => {
    expect(withAlpha('#8fd3ff', 0.5)).toBe('rgb(143 211 255 / 0.5)')
    expect(withAlpha('rgb(1 2 3)', 0.5)).toBe('rgb(1 2 3)')
  })

  it('unusedPaletteColor picks the first free hex palette token, else the category default', () => {
    root.setProperty('--color-chart-1', '#8fd3ff')
    root.setProperty('--color-aurora-1', '#3ddbb3')
    root.setProperty('--color-category-default', '#9aa6c8')
    expect(unusedPaletteColor(['#9aa6c8', '#8FD3FF'])).toBe('#3ddbb3')
    expect(unusedPaletteColor(['#8fd3ff', '#3ddbb3'])).toBe('#9aa6c8')
  })
})
