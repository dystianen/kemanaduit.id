import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, ref } from 'vue'
import {
  PULL_HOLD,
  PULL_MAX,
  PULL_TRIGGER,
  pullDistance,
  usePullToRefresh,
} from '@/shared/lib/usePullToRefresh'

function touch(el: HTMLElement, type: string, y?: number) {
  const e = new Event(type, { bubbles: true, cancelable: true }) as Event & {
    touches: { clientY: number }[]
  }
  Object.defineProperty(e, 'touches', { value: y === undefined ? [] : [{ clientY: y }] })
  el.dispatchEvent(e)
  return e
}

describe('pullDistance', () => {
  it('is 0 for upward or no movement and never exceeds the max', () => {
    expect(pullDistance(-20)).toBe(0)
    expect(pullDistance(0)).toBe(0)
    expect(pullDistance(10_000)).toBeLessThanOrEqual(PULL_MAX)
  })

  it('resists: the content moves less than the finger', () => {
    expect(pullDistance(100)).toBeLessThan(100)
    expect(pullDistance(200)).toBeGreaterThan(pullDistance(100))
  })
})

describe('usePullToRefresh', () => {
  let el: HTMLElement

  beforeEach(() => {
    vi.useFakeTimers()
    vi.stubGlobal(
      'matchMedia',
      vi.fn((q: string) => ({ matches: q.includes('coarse'), media: q })),
    )
    el = document.createElement('div')
    document.body.appendChild(el)
  })

  afterEach(() => {
    vi.useRealTimers()
    vi.unstubAllGlobals()
    el.remove()
  })

  async function setup(onRefresh = vi.fn(() => Promise.resolve())) {
    const scope = effectScope()
    const target = ref<HTMLElement | null>(null)
    const api = scope.run(() => usePullToRefresh(target, onRefresh))!
    target.value = el
    await nextTick()
    return { api, onRefresh, scope }
  }

  it('refreshes after a pull past the trigger and holds until done', async () => {
    const { api, onRefresh } = await setup()
    touch(el, 'touchstart', 100)
    const move = touch(el, 'touchmove', 400)
    expect(move.defaultPrevented).toBe(true)
    expect(api.distance.value).toBeGreaterThanOrEqual(PULL_TRIGGER)
    touch(el, 'touchend')
    expect(onRefresh).toHaveBeenCalledOnce()
    expect(api.refreshing.value).toBe(true)
    expect(api.distance.value).toBe(PULL_HOLD)
    await vi.advanceTimersByTimeAsync(700)
    expect(api.refreshing.value).toBe(false)
    expect(api.distance.value).toBe(0)
  })

  it('springs back without refreshing on a short pull', async () => {
    const { api, onRefresh } = await setup()
    touch(el, 'touchstart', 100)
    touch(el, 'touchmove', 130)
    expect(api.distance.value).toBeGreaterThan(0)
    expect(api.distance.value).toBeLessThan(PULL_TRIGGER)
    touch(el, 'touchend')
    expect(onRefresh).not.toHaveBeenCalled()
    expect(api.distance.value).toBe(0)
  })

  it('ignores pulls that start while scrolled down', async () => {
    const { api, onRefresh } = await setup()
    el.scrollTop = 200
    Object.defineProperty(el, 'scrollTop', { value: 200, configurable: true })
    touch(el, 'touchstart', 100)
    const move = touch(el, 'touchmove', 400)
    expect(move.defaultPrevented).toBe(false)
    touch(el, 'touchend')
    expect(api.distance.value).toBe(0)
    expect(onRefresh).not.toHaveBeenCalled()
  })

  it('does nothing on non-touch (fine pointer) devices', async () => {
    vi.stubGlobal(
      'matchMedia',
      vi.fn((q: string) => ({ matches: false, media: q })),
    )
    const { api, onRefresh } = await setup()
    touch(el, 'touchstart', 100)
    touch(el, 'touchmove', 400)
    touch(el, 'touchend')
    expect(api.distance.value).toBe(0)
    expect(onRefresh).not.toHaveBeenCalled()
  })
})
