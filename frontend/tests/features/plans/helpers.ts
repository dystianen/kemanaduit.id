import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import type { Component } from 'vue'
import type { Me } from '@/shared/api/types'

export const json = (body: unknown, status = 200) =>
  new Response(status === 204 ? null : JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  })

export const me: Me = {
  id: 7,
  display_name: 'Budi',
  telegram_username: null,
  telegram_linked: false,
  google_email: null,
  timezone: 'Asia/Jakarta',
  timezone_auto: false,
  period_start_day: 1,
  language: 'id',
  reminder_enabled: true,
  reminder_hour: 20,
  weekly_summary: true,
  active_group_id: 1,
  groups: [{ id: 1, name: 'G', is_personal: true, role: 'owner', member_count: 1 }],
}

export async function mountPage(page: Component) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  const w = mount(page, {
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return w
}

export function requests(fetchMock: { mock: { calls: unknown[][] } }) {
  return fetchMock.mock.calls.map(([url, init]) => {
    const i = init as RequestInit | undefined
    return {
      url: String(url),
      method: i?.method ?? 'GET',
      body: i?.body ? JSON.parse(String(i.body)) : undefined,
    }
  })
}

export async function fill(sel: string, value: string) {
  const el = document.body.querySelector<HTMLInputElement>(sel)
  if (!el) throw new Error(`missing ${sel}`)
  el.value = value
  el.dispatchEvent(new Event('input'))
  await flushPromises()
}

export async function submitForm(sel: string) {
  document.body.querySelector(sel)?.dispatchEvent(new Event('submit', { cancelable: true }))
  await flushPromises()
}

export function clickButton(text: string) {
  const b = Array.from(document.body.querySelectorAll('button')).find(
    (x) => x.textContent?.trim() === text,
  )
  if (!b) throw new Error(`missing button ${text}`)
  b.click()
}
