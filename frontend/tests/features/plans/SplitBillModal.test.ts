import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import SplitBillModal from '@/features/debts/components/SplitBillModal.vue'
import { shares } from '@/features/debts/split'

describe('split shares', () => {
  it('matches the server rules', () => {
    expect(shares(300000, true, [null, null])).toEqual({ mine: 100000, each: [100000, 100000] })
    expect(shares(100000, true, [null, null])).toEqual({ mine: 33334, each: [33333, 33333] })
    expect(shares(300000, true, [150000, null])).toEqual({ mine: 75000, each: [150000, 75000] })
    expect(shares(100000, false, [null, null, null])).toEqual({
      mine: 0,
      each: [33334, 33333, 33333],
    })
    expect(shares(90000, false, [40000, 40000])).toBeNull()
    expect(shares(90000, true, [100000])).toBeNull()
  })
})

describe('SplitBillModal', () => {
  it('previews shares and submits names with equal parts', async () => {
    const w = mount(SplitBillModal, {
      attachTo: document.body,
      props: {
        open: false,
        categories: [],
        wallets: [],
        members: ['Budi'],
        today: '2026-12-25',
      },
    })
    await w.setProps({ open: true })
    await flushPromises()
    const set = async (sel: string, v: string) => {
      const el = document.body.querySelector<HTMLInputElement>(sel)!
      el.value = v
      el.dispatchEvent(new Event('input'))
      await flushPromises()
    }
    await set('[data-test="split-note"]', 'Makan malam')
    await set('[data-test="split-amount"]', '300000')
    await set('[data-test="split-person-0"]', 'Andi')
    // Quick pick of a group member adds a second person.
    Array.from(document.body.querySelectorAll('button'))
      .find((b) => b.textContent?.includes('+ Budi'))!
      .click()
    await flushPromises()
    expect(document.body.querySelector('[data-test="split-preview"]')?.textContent).toContain(
      'Bagianmu Rp100.000',
    )
    document.body
      .querySelector('[data-test="split-form"]')!
      .dispatchEvent(new Event('submit', { cancelable: true }))
    await flushPromises()
    expect(w.emitted('submit')?.[0]?.[0]).toEqual({
      note: 'Makan malam',
      amount: 300000,
      category_id: null,
      wallet_id: null,
      occurred_on: '2026-12-25',
      include_me: true,
      people: [
        { name: 'Andi', amount: null },
        { name: 'Budi', amount: null },
      ],
    })
    w.unmount()
    document.body.innerHTML = ''
  })
})
