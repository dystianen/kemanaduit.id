import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, nextTick } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import SettingsPage from '@/features/settings/pages/SettingsPage.vue'
import type { AppConfig, Me } from '@/shared/api/types'
import { currentLocale, LOCALE_KEY } from '@/shared/i18n'
import { useToast } from '@/shared/ui/useToast'

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const me: Me = {
  id: 7,
  display_name: 'Budi',
  telegram_username: 'budi_tg',
  telegram_linked: true,
  google_email: null,
  timezone: 'Asia/Jakarta',
  timezone_auto: false,
  period_start_day: 1,
  language: 'id',
  reminder_enabled: true,
  reminder_hour: 20,
  weekly_summary: true,
  active_group_id: 1,
  groups: [{ id: 1, name: 'Personal', is_personal: true, role: 'owner', member_count: 1 }],
}

let config: AppConfig = { bot_username: 'test_bot', dev_login: false, google_client_id: null }

const fetchMock = vi.fn<typeof fetch>()
let w: VueWrapper | null = null

const el = <T extends HTMLElement>(sel: string) => {
  const e = document.body.querySelector<T>(sel)
  if (!e) throw new Error(`missing ${sel}`)
  return e
}
async function set(sel: string, value: string) {
  const input = el<HTMLInputElement | HTMLSelectElement>(sel)
  input.value = value
  input.dispatchEvent(new Event(input instanceof HTMLSelectElement ? 'change' : 'input'))
  await nextTick()
}
const submit = async () => {
  el('form[data-test="settings-form"]').dispatchEvent(new Event('submit', { cancelable: true }))
  await flushPromises()
}

const Blank = defineComponent({ template: '<div />' })

async function mountPage() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Blank },
      { path: '/setup', name: 'setup', component: Blank },
    ],
  })
  await router.push('/')
  const queryClient = new QueryClient()
  queryClient.setQueryData(['config'], config)
  w = mount(SettingsPage, {
    attachTo: document.body,
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
}

describe('SettingsPage', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    useSessionStore().setMe(me)
    vi.stubGlobal('fetch', fetchMock)
  })
  afterEach(() => {
    w?.unmount()
    w = null
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    config = { bot_username: 'test_bot', dev_login: false, google_client_id: null }
    document.body.innerHTML = ''
  })

  it('shows the profile and the linked Telegram account', async () => {
    await mountPage()
    expect(el<HTMLInputElement>('[data-test="settings-name"]').value).toBe('Budi')
    expect(document.body.querySelector('[data-test="settings-start-day"]')).toBeNull()
    expect(el('[data-test="settings-telegram"]').textContent?.trim()).toBe('@budi_tg')
  })

  it('links to the setup guide', async () => {
    fetchMock.mockImplementation(async () => json({}))
    await mountPage()
    expect(
      document.body.querySelector('[data-test="settings-open-guide"]')?.getAttribute('href'),
    ).toBe('/setup')
  })

  it('includes the Install Aplikasi card', async () => {
    await mountPage()
    expect(el('#install-heading').textContent).toBe('Install Aplikasi')
  })

  it('save PATCHes /me and puts the response in the session (period follows)', async () => {
    fetchMock.mockImplementation(async (_u, init) =>
      json({ ...me, ...(JSON.parse(String(init?.body)) as object) }),
    )
    await mountPage()
    await set('[data-test="settings-zone"]', '__other__')
    await set('[data-test="settings-zone-other"]', 'Asia/Singapore')
    await submit()
    const [url, init] = fetchMock.mock.calls[0] ?? []
    expect(String(url)).toBe('/api/me')
    expect(init?.method).toBe('PATCH')
    expect(JSON.parse(String(init?.body))).toEqual({
      display_name: 'Budi',
      timezone: 'Asia/Singapore',
      timezone_auto: false,
    })
    expect(useSessionStore().me?.timezone).toBe('Asia/Singapore')
  })

  it('automatic timezone follows the device and saves as auto', async () => {
    const spy = vi
      .spyOn(Intl.DateTimeFormat.prototype, 'resolvedOptions')
      .mockReturnValue({ timeZone: 'Asia/Makassar' } as Intl.ResolvedDateTimeFormatOptions)
    fetchMock.mockImplementation(async (_u, init) =>
      json({ ...me, ...(JSON.parse(String(init?.body)) as object) }),
    )
    await mountPage()
    const select = el<HTMLSelectElement>('[data-test="settings-zone"]')
    expect(select.querySelector('option[value="__auto__"]')?.textContent).toContain('WITA')
    await set('[data-test="settings-zone"]', '__auto__')
    await submit()
    expect(JSON.parse(String(fetchMock.mock.calls[0]?.[1]?.body))).toEqual({
      display_name: 'Budi',
      timezone: 'Asia/Makassar',
      timezone_auto: true,
    })
    spy.mockRestore()
  })

  it('a server 422 on the profile is shown inline', async () => {
    fetchMock.mockImplementation(async () =>
      json({ error: 'validation', message: 'Zona waktu tidak dikenal.' }, 422),
    )
    await mountPage()
    await submit()
    expect(document.body.querySelector('[role="alert"]')?.textContent).toContain(
      'Zona waktu tidak dikenal.',
    )
  })

  it('unsaved edits survive a session update (e.g. a group switch)', async () => {
    await mountPage()
    await set('[data-test="settings-name"]', 'Budi Baru')
    useSessionStore().setMe({ ...me, active_group_id: 2 })
    await flushPromises()
    expect(el<HTMLInputElement>('[data-test="settings-name"]').value).toBe('Budi Baru')
  })

  it('after a successful save the form shows the saved values', async () => {
    fetchMock.mockImplementation(async () => json({ ...me, display_name: 'Budi S.' }))
    await mountPage()
    await set('[data-test="settings-name"]', '  Budi S.  ')
    await submit()
    expect(el<HTMLInputElement>('[data-test="settings-name"]').value).toBe('Budi S.')
  })

  describe('Siklus bulanan', () => {
    const click = async (sel: string) => {
      el(sel).click()
      await nextTick()
    }
    const pressed = (sel: string) => el(sel).getAttribute('aria-pressed')

    beforeEach(() => {
      vi.useFakeTimers({ toFake: ['Date'] })
      vi.setSystemTime(new Date(2026, 11, 24, 12, 0, 0))
    })
    afterEach(() => vi.useRealTimers())

    it('preset selection sets the value and the preview', async () => {
      await mountPage()
      expect(pressed('[data-test="cycle-preset-1"]')).toBe('true')
      expect(el('[data-test="cycle-preview"]').textContent).toContain(
        'Periode berjalan: Desember 2026',
      )
      await click('[data-test="cycle-preset-25"]')
      expect(pressed('[data-test="cycle-preset-25"]')).toBe('true')
      expect(pressed('[data-test="cycle-preset-1"]')).toBe('false')
      const text = el('[data-test="cycle-preview"]').textContent ?? ''
      expect(text).toContain('Periode berjalan: 25 Nov – 24 Des 2026')
      expect(text).toContain('Periode berikutnya mulai: 25 Des 2026')
      await click('[data-test="cycle-preset-31"]')
      expect(el('[data-test="cycle-preview"]').textContent).toContain(
        'Periode berjalan: 30 Nov – 30 Des 2026',
      )
    })

    it('custom input is validated 1–31', async () => {
      await mountPage()
      await click('[data-test="cycle-preset-other"]')
      await set('[data-test="cycle-custom"]', '32')
      expect(document.body.textContent).toContain('Isi angka 1 sampai 31.')
      await set('[data-test="cycle-custom"]', '0')
      expect(document.body.textContent).toContain('Isi angka 1 sampai 31.')
      el('form[data-test="cycle-form"]').dispatchEvent(new Event('submit', { cancelable: true }))
      await flushPromises()
      expect(fetchMock).not.toHaveBeenCalled()
      await set('[data-test="cycle-custom"]', '15')
      expect(document.body.textContent).not.toContain('Isi angka 1 sampai 31.')
      expect(el('[data-test="cycle-preview"]').textContent).toContain(
        'Periode berjalan: 15 Des 2026 – 14 Jan 2027',
      )
    })

    it('save sends PATCH {period_start_day} and updates the session', async () => {
      fetchMock.mockImplementation(async (_u, init) =>
        json({ ...me, ...(JSON.parse(String(init?.body)) as object) }),
      )
      await mountPage()
      await click('[data-test="cycle-preset-25"]')
      el('form[data-test="cycle-form"]').dispatchEvent(new Event('submit', { cancelable: true }))
      await flushPromises()
      const [url, init] = fetchMock.mock.calls[0] ?? []
      expect(String(url)).toBe('/api/me')
      expect(init?.method).toBe('PATCH')
      expect(JSON.parse(String(init?.body))).toEqual({ period_start_day: 25 })
      expect(useSessionStore().me?.period_start_day).toBe(25)
      expect(useToast().toasts.value.map((t) => t.message)).toContain('Siklus bulanan disimpan.')
    })
  })

  describe('Bahasa / Language', () => {
    it('PATCHes the language, switches the UI without a reload and toasts in English', async () => {
      fetchMock.mockImplementation(async () => json({ ...me, language: 'en' }))
      await mountPage()
      expect(el('#profile-heading').textContent).toBe('Profil')
      expect(el('[data-test="language-id"]').getAttribute('aria-pressed')).toBe('true')

      el<HTMLButtonElement>('[data-test="language-en"]').click()
      await flushPromises()

      const [url, init] = fetchMock.mock.calls[0]
      expect(url).toBe('/api/me')
      expect(init?.method).toBe('PATCH')
      expect(JSON.parse(String(init?.body))).toEqual({ language: 'en' })
      expect(useSessionStore().me?.language).toBe('en')
      expect(currentLocale()).toBe('en')
      expect(localStorage.getItem(LOCALE_KEY)).toBe('en')
      expect(document.documentElement.lang).toBe('en')
      // Same mounted page, re-rendered in English.
      expect(el('#profile-heading').textContent).toBe('Profile')
      expect(el('[data-test="language-en"]').getAttribute('aria-pressed')).toBe('true')
      expect(useToast().toasts.value.map((t) => t.message)).toContain('Language set to English.')
    })

    it('switching back to Indonesian toasts in Indonesian', async () => {
      useSessionStore().setMe({ ...me, language: 'en' })
      fetchMock.mockImplementation(async () => json(me))
      await mountPage()

      el<HTMLButtonElement>('[data-test="language-id"]').click()
      await flushPromises()

      expect(currentLocale()).toBe('id')
      expect(useToast().toasts.value.map((t) => t.message)).toContain(
        'Bahasa diganti ke Bahasa Indonesia.',
      )
    })

    it('a failed PATCH keeps the language', async () => {
      fetchMock.mockImplementation(async () =>
        json({ error: 'internal', message: 'Server error' }, 500),
      )
      await mountPage()
      el<HTMLButtonElement>('[data-test="language-en"]').click()
      await flushPromises()
      expect(currentLocale()).toBe('id')
      expect(useSessionStore().me?.language).toBe('id')
    })
  })

  it('reminders: the daily switch PATCHes reminder_enabled and follows the reply', async () => {
    fetchMock.mockImplementation(async () => json({ ...me, reminder_enabled: false }))
    await mountPage()
    const sw = el<HTMLButtonElement>('[data-test="switch-reminder_enabled"]')
    expect(sw.getAttribute('aria-checked')).toBe('true')
    expect(document.body.querySelector('[data-test="reminder-hour"]')).not.toBeNull()
    sw.click()
    await flushPromises()
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/me')
    expect(init?.method).toBe('PATCH')
    expect(JSON.parse(String(init?.body))).toEqual({ reminder_enabled: false })
    expect(sw.getAttribute('aria-checked')).toBe('false')
    expect(document.body.querySelector('[data-test="reminder-hour"]')).toBeNull()
  })

  it('reminders: picking an hour PATCHes reminder_hour', async () => {
    fetchMock.mockImplementation(async () => json({ ...me, reminder_hour: 21 }))
    await mountPage()
    await set('[data-test="reminder-hour"]', '21')
    await flushPromises()
    const [, init] = fetchMock.mock.calls[0]
    expect(JSON.parse(String(init?.body))).toEqual({ reminder_hour: 21 })
  })

  it('connects Telegram: opens the t.me link and picks up the connection on return', async () => {
    useSessionStore().setMe({ ...me, telegram_username: null, telegram_linked: false })
    const tab = { location: { href: '' }, close: vi.fn() }
    vi.stubGlobal(
      'open',
      vi.fn(() => tab),
    )
    fetchMock.mockResolvedValueOnce(json({ url: 'https://t.me/test_bot?start=link_abc' }))
    await mountPage()
    expect(el('[data-test="settings-telegram"]').textContent).toContain('Belum terhubung')

    el<HTMLButtonElement>('[data-test="connect-telegram"]').click()
    await flushPromises()
    expect(fetchMock.mock.calls[0]?.[0]).toBe('/api/me/telegram-link')
    expect(tab.location.href).toBe('https://t.me/test_bot?start=link_abc')
    expect(document.body.textContent).toContain('Tekan Start di Telegram')

    fetchMock.mockResolvedValueOnce(json({ ...me, telegram_username: 'budi_tg' }))
    window.dispatchEvent(new Event('focus'))
    await flushPromises()
    expect(el('[data-test="settings-telegram"]').textContent).toContain('@budi_tg')
    expect(document.body.querySelector('[data-test="connect-telegram"]')).toBeNull()
  })

  it('shows the connected Google email', async () => {
    useSessionStore().setMe({ ...me, google_email: 'budi@mail.com' })
    config = { ...config, google_client_id: 'cid' }
    await mountPage()
    expect(el('[data-test="settings-google"]').textContent).toContain('budi@mail.com')
    expect(document.body.querySelector('[data-test="google-signin"]')).toBeNull()
  })
})
