import { mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import CategoryFormModal from '@/features/categories/components/CategoryFormModal.vue'
import WalletFormModal from '@/features/wallets/components/WalletFormModal.vue'

const q = <T extends Element = HTMLElement>(sel: string) => document.body.querySelector<T>(sel)

let w: VueWrapper | null = null

afterEach(() => {
  w?.unmount()
  w = null
})

async function mountOpen(component: typeof CategoryFormModal | typeof WalletFormModal) {
  w = mount(component, { props: { open: true }, attachTo: document.body })
  await nextTick()
  await nextTick()
  return w
}

async function setInput(sel: string, value: string) {
  const el = q<HTMLInputElement>(sel)
  if (!el) throw new Error(`missing ${sel}`)
  el.value = value
  el.dispatchEvent(new Event('input'))
  await nextTick()
}

async function submit(form: string) {
  q<HTMLFormElement>(`form[data-test="${form}"]`)?.dispatchEvent(
    new Event('submit', { cancelable: true }),
  )
  await nextTick()
}

const text = () => document.body.textContent ?? ''

describe('CategoryFormModal limits', () => {
  it('caps the name with maxlength 50', async () => {
    await mountOpen(CategoryFormModal)
    expect(q<HTMLInputElement>('[data-test="category-name"]')?.getAttribute('maxlength')).toBe('50')
  })

  it('rejects a keyword over 40 characters', async () => {
    const wrapper = await mountOpen(CategoryFormModal)
    await setInput('[data-test="category-name"]', 'Hobi')
    await setInput('[data-test="category-keywords"]', `gym, ${'a'.repeat(41)}`)
    await submit('category-form')
    expect(text()).toContain('Keyword maksimal 40 karakter.')
    expect(wrapper.emitted('submit')).toBeUndefined()
  })

  it('rejects an icon over 16 bytes', async () => {
    const wrapper = await mountOpen(CategoryFormModal)
    await setInput('[data-test="category-name"]', 'Hobi')
    await setInput('[data-test="category-icon"]', '😀😀😀😀😀')
    await submit('category-form')
    expect(text()).toContain('Ikon terlalu panjang.')
    expect(wrapper.emitted('submit')).toBeUndefined()
  })
})

describe('WalletFormModal limits', () => {
  it('caps the name with maxlength 50', async () => {
    await mountOpen(WalletFormModal)
    expect(q<HTMLInputElement>('[data-test="wallet-name"]')?.getAttribute('maxlength')).toBe('50')
  })

  it('rejects an alias over 40 characters', async () => {
    const wrapper = await mountOpen(WalletFormModal)
    await setInput('[data-test="wallet-name"]', 'BCA')
    await setInput('[data-test="wallet-aliases"]', `bca, ${'b'.repeat(41)}`)
    await submit('wallet-form')
    expect(text()).toContain('Alias maksimal 40 karakter.')
    expect(wrapper.emitted('submit')).toBeUndefined()
  })

  it('accepts a 40-character alias', async () => {
    const wrapper = await mountOpen(WalletFormModal)
    await setInput('[data-test="wallet-name"]', 'BCA')
    await setInput('[data-test="wallet-aliases"]', 'b'.repeat(40))
    await submit('wallet-form')
    expect(wrapper.emitted('submit')?.[0]?.[0]).toMatchObject({ aliases: ['b'.repeat(40)] })
  })
})
