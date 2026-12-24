import { afterEach, describe, expect, it } from 'vitest'
import {
  canvasColor,
  distinctColors,
  token,
  unusedPaletteColor,
  withAlpha,
} from '@/shared/lib/color'

const root = document.documentElement.style
const SEED = '#94a3b8'
const CAT = ['#d4f75c', '#5ce6e6', '#c9b8ff', '#ff9b85', '#e9d8a6', '#8ef0c0', '#ff9fc8', '#cfcfd4']

describe('color', () => {
  afterEach(() => (root.cssText = ''))

  it('token falls back to a built-in constant when the stylesheet value is empty', () => {
    expect(token('color-chart-1')).toBe('#d4f75c')
    root.setProperty('--color-chart-1', '#123456')
    expect(token('color-chart-1')).toBe('#123456')
    expect(token('no-such-token')).toBe('')
  })

  it('assigns the category palette in order, treating the seed colour as unset', () => {
    expect(distinctColors([SEED, SEED, SEED])).toEqual(CAT.slice(0, 3))
  })

  it('keeps user-set colours and skips them when assigning the palette', () => {
    // Item 2 chose cyan (cat-2), so seed items skip it.
    expect(distinctColors([SEED, '#5CE6E6', SEED, '#5ce6e6'])).toEqual([
      '#d4f75c',
      '#5ce6e6',
      '#c9b8ff',
      // A duplicate user colour gets the next free palette colour.
      '#ff9b85',
    ])
  })

  it('never repeats a colour for 8 items, whatever their own colours', () => {
    const cases = [
      Array(8).fill(SEED),
      Array(8).fill('#d4f75c'),
      [SEED, '#cfcfd4', SEED, '#8ef0c0', '', SEED, '#8EF0C0', SEED],
      ['#123456', SEED, SEED, SEED, SEED, SEED, SEED, SEED],
    ]
    for (const colors of cases) {
      const out = distinctColors(colors)
      expect(out).toHaveLength(8)
      expect(new Set(out).size).toBe(8)
    }
  })

  it('withAlpha emits canvas-safe rgba for hex and rgb() input', () => {
    expect(withAlpha('#d4f75c', 0.5)).toBe('rgba(212, 247, 92, 0.5)')
    expect(withAlpha('#fff', 0.2)).toBe('rgba(255, 255, 255, 0.2)')
    expect(withAlpha('rgb(1 2 3 / 0.4)', 0.5)).toBe('rgba(1, 2, 3, 0.5)')
    expect(withAlpha('', 0.5)).toBe('rgba(0, 0, 0, 0)')
    expect(withAlpha('hsl(1 2% 3%)', 0.5)).toBe('hsl(1 2% 3%)')
    expect(canvasColor('rgb(24 24 26 / 0.94)')).toBe('rgba(24, 24, 26, 0.94)')
  })

  it('unusedPaletteColor picks the first free palette token, else the category default', () => {
    expect(unusedPaletteColor(['#9e9ea3', '#D4F75C'])).toBe('#5ce6e6')
    expect(unusedPaletteColor(CAT)).toBe('#9e9ea3')
  })
})
