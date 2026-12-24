import { afterEach, describe, expect, it, vi } from 'vitest'
import { easeOutCubic, motionMs, prefersReducedMotion } from '@/shared/lib/motion'

function mockReducedMotion(reduce: boolean) {
  vi.stubGlobal(
    'matchMedia',
    vi.fn((query: string) => ({
      matches: reduce && query.includes('prefers-reduced-motion: reduce'),
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })),
  )
}

describe('motion', () => {
  afterEach(() => vi.unstubAllGlobals())

  it('reads prefers-reduced-motion from matchMedia', () => {
    mockReducedMotion(true)
    expect(prefersReducedMotion()).toBe(true)
    expect(motionMs(360)).toBe(0)

    mockReducedMotion(false)
    expect(prefersReducedMotion()).toBe(false)
    expect(motionMs(360)).toBe(360)
  })

  it('treats a missing matchMedia as full motion', () => {
    vi.stubGlobal('matchMedia', undefined)
    expect(prefersReducedMotion()).toBe(false)
  })

  it('easeOutCubic runs 0 → 1 and decelerates', () => {
    expect(easeOutCubic(0)).toBe(0)
    expect(easeOutCubic(1)).toBe(1)
    expect(easeOutCubic(0.5)).toBeGreaterThan(0.5)
  })
})
