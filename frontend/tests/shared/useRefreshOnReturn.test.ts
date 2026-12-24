import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { RETURN_MIN_HIDDEN_MS, useRefreshOnReturn } from '@/shared/lib/useRefreshOnReturn'

let state: DocumentVisibilityState = 'visible'
Object.defineProperty(document, 'visibilityState', { get: () => state, configurable: true })

function setVisibility(v: DocumentVisibilityState) {
  state = v
  document.dispatchEvent(new Event('visibilitychange'))
}

function setup() {
  let t = 0
  const onReturn = vi.fn()
  const wrapper = mount(
    defineComponent({
      setup() {
        useRefreshOnReturn(onReturn, () => t)
        return () => h('div')
      },
    }),
  )
  return { onReturn, wrapper, advance: (ms: number) => (t += ms) }
}

describe('useRefreshOnReturn', () => {
  afterEach(() => {
    state = 'visible'
  })

  it('fires when the app comes back after being hidden', () => {
    const { onReturn, advance } = setup()
    setVisibility('hidden')
    advance(5_000)
    setVisibility('visible')
    expect(onReturn).toHaveBeenCalledOnce()
  })

  it('ignores very short blips', () => {
    const { onReturn, advance } = setup()
    setVisibility('hidden')
    advance(RETURN_MIN_HIDDEN_MS - 1)
    setVisibility('visible')
    expect(onReturn).not.toHaveBeenCalled()
  })

  it('fires on restore from the back/forward cache', () => {
    const { onReturn } = setup()
    const e = new Event('pageshow') as PageTransitionEvent
    Object.defineProperty(e, 'persisted', { value: true })
    window.dispatchEvent(e)
    expect(onReturn).toHaveBeenCalledOnce()
  })

  it('stops listening after unmount', () => {
    const { onReturn, wrapper, advance } = setup()
    wrapper.unmount()
    setVisibility('hidden')
    advance(5_000)
    setVisibility('visible')
    expect(onReturn).not.toHaveBeenCalled()
  })
})
