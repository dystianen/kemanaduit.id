import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import AppButton from '@/shared/ui/AppButton.vue'

const router = createRouter({
  history: createMemoryHistory(),
  routes: [{ path: '/', name: 'home', component: { render: () => null } }],
})

describe('AppButton', () => {
  it('external link has href when enabled', () => {
    const w = mount(AppButton, { props: { href: 'https://t.me/x' } })
    expect(w.find('a').attributes('href')).toBe('https://t.me/x')
  })

  it('disabled external link has no href and is out of the tab order', () => {
    const w = mount(AppButton, { props: { href: 'https://t.me/x', disabled: true } })
    const a = w.find('a')
    expect(a.attributes('href')).toBeUndefined()
    expect(a.attributes('aria-disabled')).toBe('true')
    expect(a.attributes('tabindex')).toBe('-1')
  })

  it('loading router link has no href', () => {
    const w = mount(AppButton, {
      props: { to: { name: 'home' }, loading: true },
      global: { plugins: [router] },
    })
    const a = w.find('a')
    expect(a.attributes('href')).toBeUndefined()
    expect(a.attributes('tabindex')).toBe('-1')
  })
})
