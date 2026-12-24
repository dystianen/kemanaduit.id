import { describe, expect, it } from 'vitest'
import { trendColors } from '@/features/reports/components/chartTheme'

// No stylesheet in jsdom: tokens resolve to the fallbacks in `color.ts`.
describe('trendColors', () => {
  it('onAccent draws dark ink on the lime card', () => {
    const c = trendColors('onAccent')
    expect(c.line).toBe('rgba(18, 18, 18, 1)')
    expect(c.previous).toBe('rgba(18, 18, 18, 0.35)')
    expect(c.fillTop).toBe('rgba(18, 18, 18, 0.08)')
    expect(c.fillBottom).toBe('rgba(18, 18, 18, 0)')
    expect(c.grid).toBe('rgba(18, 18, 18, 0.1)')
    expect(c.ticks).toBe('rgba(18, 18, 18, 0.7)')
    // The hovered point is ringed with the card colour; tooltip dots stay readable on dark glass.
    expect(c.pointRing).toBe('rgba(212, 247, 92, 1)')
    expect(c.dotCurrent).toBe('rgba(212, 247, 92, 1)')
  })

  it('default draws a lime line and a neutral dashed comparison on glass', () => {
    const c = trendColors('default')
    expect(c.line).toBe('rgba(212, 247, 92, 1)')
    expect(c.previous).toBe('rgba(244, 244, 242, 0.45)')
    expect(c.pointRing).toBe('rgba(22, 22, 23, 1)')
    expect(c.ticks).toBe('rgba(244, 244, 242, 0.6)')
  })
})
