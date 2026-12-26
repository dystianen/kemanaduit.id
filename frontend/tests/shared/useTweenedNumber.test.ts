import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, ref } from 'vue'
import { resetTweenIntro, useTweenedNumber } from '@/shared/lib/useTweenedNumber'

function mockReducedMotion(reduce: boolean) {
  vi.stubGlobal(
    'matchMedia',
    vi.fn((query: string) => ({ matches: reduce && query.includes('reduce'), media: query })),
  )
}

/** Manual rAF clock: `advance(ms)` runs every frame due within that time, 16 ms apart. */
let now = 0
let queue: { id: number; cb: FrameRequestCallback }[] = []
function advance(ms: number) {
  const end = now + ms
  while (now < end) {
    now += 16
    const due = queue
    queue = []
    due.forEach((f) => f.cb(now))
  }
}

describe('useTweenedNumber', () => {
  beforeEach(() => {
    resetTweenIntro()
    now = 0
    queue = []
    let seq = 0
    vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => {
      queue.push({ id: ++seq, cb })
      return seq
    })
    vi.stubGlobal('cancelAnimationFrame', (id: number) => {
      queue = queue.filter((f) => f.id !== id)
    })
  })
  afterEach(() => vi.unstubAllGlobals())

  it('counts from 0 to the target, then from there to the next target', async () => {
    mockReducedMotion(false)
    const scope = effectScope()
    const source = ref(1_000_000)
    const value = scope.run(() => useTweenedNumber(source, 600))!

    expect(value.value).toBe(0)
    advance(300)
    expect(value.value).toBeGreaterThan(0)
    expect(value.value).toBeLessThan(1_000_000)
    expect(Number.isInteger(value.value)).toBe(true)
    advance(400)
    expect(value.value).toBe(1_000_000)

    source.value = 400_000
    await nextTick()
    advance(100)
    expect(value.value).toBeLessThan(1_000_000)
    expect(value.value).toBeGreaterThan(400_000)
    advance(600)
    expect(value.value).toBe(400_000)
    scope.stop()
  })

  it('counts up only on the first page load; later mounts show the number directly', async () => {
    mockReducedMotion(false)
    vi.useFakeTimers({ toFake: ['Date'] })
    const first = effectScope()
    const a = first.run(() => useTweenedNumber(ref(500_000), 600))!
    expect(a.value).toBe(0)
    advance(700)
    expect(a.value).toBe(500_000)
    first.stop()

    vi.advanceTimersByTime(5_000)
    const later = effectScope()
    const source = ref(0)
    const b = later.run(() => useTweenedNumber(source, 600))!
    source.value = 750_000
    await nextTick()
    expect(b.value).toBe(750_000)
    expect(queue).toHaveLength(0)

    source.value = 800_000
    await nextTick()
    expect(queue).toHaveLength(1)
    advance(700)
    expect(b.value).toBe(800_000)
    later.stop()
    vi.useRealTimers()
  })

  it('jumps immediately under prefers-reduced-motion', async () => {
    mockReducedMotion(true)
    const scope = effectScope()
    const source = ref(250_000)
    const value = scope.run(() => useTweenedNumber(source))!
    expect(value.value).toBe(250_000)

    source.value = -5_000
    await nextTick()
    expect(value.value).toBe(-5_000)
    expect(queue).toHaveLength(0)
    scope.stop()
  })

  it('stops its frame loop when the scope is disposed', () => {
    mockReducedMotion(false)
    const scope = effectScope()
    scope.run(() => useTweenedNumber(ref(10), 600))
    expect(queue).toHaveLength(1)
    scope.stop()
    expect(queue).toHaveLength(0)
  })
})
