import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

const fetching = ref(0)
vi.mock('@tanstack/vue-query', () => ({ useIsFetching: () => fetching }))

import FetchBar from '@/layouts/FetchBar.vue'

describe('FetchBar', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    fetching.value = 0
  })
  afterEach(() => vi.useRealTimers())

  it('stays hidden for fast fetches', async () => {
    const w = mount(FetchBar)
    fetching.value = 1
    await vi.advanceTimersByTimeAsync(200)
    fetching.value = 0
    await vi.advanceTimersByTimeAsync(500)
    expect(w.classes()).not.toContain('is-visible')
  })

  it('shows after 300 ms of fetching and hides when done', async () => {
    const w = mount(FetchBar)
    fetching.value = 2
    await vi.advanceTimersByTimeAsync(350)
    expect(w.classes()).toContain('is-visible')
    fetching.value = 0
    await vi.advanceTimersByTimeAsync(0)
    expect(w.classes()).not.toContain('is-visible')
  })
})
