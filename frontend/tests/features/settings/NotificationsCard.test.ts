import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import NotificationsCard from '@/features/settings/components/NotificationsCard.vue'
import type { PushState } from '@/features/settings/lib/push'
import { json, me, requests } from '../plans/helpers'

const state = ref<PushState>('off')
vi.mock('@/features/settings/lib/push', () => ({
  usePush: () => ({
    state,
    busy: ref(false),
    refresh: vi.fn(),
    enable: vi.fn(async () => {
      state.value = 'on'
    }),
    disable: vi.fn(),
    test: vi.fn(),
  }),
}))

const fetchMock = vi.fn<typeof fetch>()

async function mountCard() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  const w = mount(NotificationsCard, {
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return w
}

describe('NotificationsCard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    state.value = 'off'
    vi.stubGlobal('fetch', fetchMock)
    fetchMock.mockImplementation(async (u, init) => {
      const url = String(u)
      if (url.endsWith('/config'))
        return json({ bot_username: 'bot', google_client_id: null, vapid_public_key: 'BKey' })
      if (url === '/api/me' && init?.method === 'PATCH')
        return json({ ...me, telegram_linked: true, ...JSON.parse(String(init.body)) })
      return json({})
    })
  })
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    document.body.innerHTML = ''
  })

  it('turning push on next to Telegram switches reminders to push so they do not double', async () => {
    useSessionStore().setMe({ ...me, telegram_linked: true, notify_via: 'telegram' })
    const w = await mountCard()
    expect(w.find('[data-test="push-via"]').exists()).toBe(false)

    await w.find('[data-test="push-enable"]').trigger('click')
    await flushPromises()
    const patch = requests(fetchMock).find((r) => r.method === 'PATCH')
    expect(patch?.body).toEqual({ notify_via: 'push' })
    expect(useSessionStore().me?.notify_via).toBe('push')
    expect(w.find('[data-test="push-via"]').text()).toContain('Telegram tidak dobel')

    await w.find('[data-test="option-both"]').trigger('click')
    await flushPromises()
    expect(useSessionStore().me?.notify_via).toBe('both')
    expect(w.find('[data-test="push-via"]').text()).toContain('akan dobel')
  })

  it('without Telegram there is nothing to choose', async () => {
    useSessionStore().setMe({ ...me, telegram_linked: false })
    const w = await mountCard()
    await w.find('[data-test="push-enable"]').trigger('click')
    await flushPromises()
    expect(requests(fetchMock).some((r) => r.method === 'PATCH')).toBe(false)
    expect(w.find('[data-test="push-on"]').exists()).toBe(true)
    expect(w.find('[data-test="push-via"]').exists()).toBe(false)
  })
})
