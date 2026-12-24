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
const CAT = ['#8fd3ff', '#7eebc0', '#b9aeff', '#ff8fa3', '#f3d58a', '#3ddbb3', '#9db4ff', '#e3a8ff']

describe('color', () => {
  afterEach(() => (root.cssText = ''))

  it('token falls back to a built-in constant when the stylesheet value is empty', () => {
    expect(token('color-chart-1')).toBe('#8fd3ff')
    root.setProperty('--color-chart-1', '#123456')
    expect(token('color-chart-1')).toBe('#123456')
    expect(token('no-such-token')).toBe('')
  })

  it('assigns the category palette in order, treating the seed colour as unset', () => {
    expect(distinctColors([SEED, SEED, SEED])).toEqual(CAT.slice(0, 3))
  })

  it('keeps user-set colours and skips them when assigning the palette', () => {
    // Item 2 chose mint (cat-2), so seed items skip it.
    expect(distinctColors([SEED, '#7EEBC0', SEED, '#7eebc0'])).toEqual([
      '#8fd3ff',
      '#7eebc0',
      '#b9aeff',
      // A duplicate user colour gets the next free palette colour.
      '#ff8fa3',
    ])
  })

  it('never repeats a colour for 8 items, whatever their own colours', () => {
    const cases = [
      Array(8).fill(SEED),
      Array(8).fill('#8fd3ff'),
      [SEED, '#e3a8ff', SEED, '#3ddbb3', '', SEED, '#3DDBB3', SEED],
      ['#123456', SEED, SEED, SEED, SEED, SEED, SEED, SEED],
    ]
    for (const colors of cases) {
      const out = distinctColors(colors)
      expect(out).toHaveLength(8)
      expect(new Set(out).size).toBe(8)
    }
  })

  it('withAlpha emits canvas-safe rgba for hex and rgb() input', () => {
    expect(withAlpha('#8fd3ff', 0.5)).toBe('rgba(143, 211, 255, 0.5)')
    expect(withAlpha('#fff', 0.2)).toBe('rgba(255, 255, 255, 0.2)')
    expect(withAlpha('rgb(1 2 3 / 0.4)', 0.5)).toBe('rgba(1, 2, 3, 0.5)')
    expect(withAlpha('', 0.5)).toBe('rgba(0, 0, 0, 0)')
    expect(withAlpha('hsl(1 2% 3%)', 0.5)).toBe('hsl(1 2% 3%)')
    expect(canvasColor('rgb(14 18 38 / 0.92)')).toBe('rgba(14, 18, 38, 0.92)')
  })

  it('unusedPaletteColor picks the first free palette token, else the category default', () => {
    expect(unusedPaletteColor(['#9aa6c8', '#8FD3FF'])).toBe('#7eebc0')
    expect(unusedPaletteColor(CAT)).toBe('#9aa6c8')
  })
})
