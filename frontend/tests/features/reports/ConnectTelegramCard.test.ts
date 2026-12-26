import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useSessionStore } from '@/features/auth/store'
import ConnectTelegramCard from '@/features/reports/components/ConnectTelegramCard.vue'
import type { Me } from '@/shared/api/types'

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const me: Me = {
  id: 7,
  display_name: 'Bu***',
  telegram_username: null,
  telegram_linked: false,
  google_email: 'bu***@mail.com',
  timezone: 'Asia/Jakarta',
  timezone_auto: true,
  period_start_day: 1,
  language: 'id',
  reminder_enabled: true,
  reminder_hour: 20,
  weekly_summary: true,
  active_group_id: 1,
  groups: [{ id: 1, name: 'Personal', is_personal: true, role: 'owner', member_count: 1 }],
}

const fetchMock = vi.fn<typeof fetch>()

function mountCard() {
  const queryClient = new QueryClient()
  queryClient.setQueryData(['config'], {
    bot_username: 'test_bot',
    dev_login: false,
    google_client_id: 'cid',
  })
  return mount(ConnectTelegramCard, {
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

describe('ConnectTelegramCard', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    localStorage.clear()
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
  })

  it('asks a Google-only account to connect Telegram, then goes away once connected', async () => {
    useSessionStore().setMe(me)
    const tab = { location: { href: '' }, close: vi.fn() }
    vi.stubGlobal(
      'open',
      vi.fn(() => tab),
    )
    fetchMock.mockResolvedValueOnce(json({ url: 'https://t.me/test_bot?start=link_abc' }))
    const w = mountCard()
    expect(w.find('[data-test="telegram-nudge"]').exists()).toBe(true)

    await w.get('[data-test="telegram-nudge-connect"]').trigger('click')
    await flushPromises()
    expect(fetchMock.mock.calls[0]?.[0]).toBe('/api/me/telegram-link')
    expect(tab.location.href).toBe('https://t.me/test_bot?start=link_abc')
    expect(w.text()).toContain('Tekan Start di Telegram')

    fetchMock.mockResolvedValueOnce(json({ ...me, telegram_linked: true }))
    window.dispatchEvent(new Event('focus'))
    await flushPromises()
    expect(w.find('[data-test="telegram-nudge"]').exists()).toBe(false)
  })

  it('is not shown when Telegram is already connected', () => {
    useSessionStore().setMe({ ...me, telegram_linked: true })
    expect(mountCard().find('[data-test="telegram-nudge"]').exists()).toBe(false)
  })

  it('"later" hides it, also after a reload', async () => {
    useSessionStore().setMe(me)
    const w = mountCard()
    await w.get('[data-test="telegram-nudge-later"]').trigger('click')
    expect(w.find('[data-test="telegram-nudge"]').exists()).toBe(false)
    expect(mountCard().find('[data-test="telegram-nudge"]').exists()).toBe(false)
  })
})
