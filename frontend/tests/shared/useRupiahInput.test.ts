/* eslint-disable vue/one-component-per-file -- test hosts are tiny inline components */
import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import { defineComponent, nextTick } from 'vue'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppInput from '@/shared/ui/AppInput.vue'

describe('useRupiahInput', () => {
  it('keeps only digits, strips leading zeros and inserts thousand separators', () => {
    const r = useRupiahInput()
    r.model.value = '0025000abc'
    expect(r.text.value).toBe('25.000')
    expect(r.value()).toBe(25000)
  })

  it('caps the input at 15 digits', () => {
    const r = useRupiahInput()
    r.model.value = '12345678901234567890'
    expect(r.value()).toBe(123456789012345)
  })

  it('setValue formats a number and empty text parses to null', () => {
    const r = useRupiahInput()
    r.setValue(5000000)
    expect(r.text.value).toBe('5.000.000')
    r.setValue(null)
    expect(r.text.value).toBe('')
    expect(r.value()).toBeNull()
  })

  it('allowNegative keeps a leading minus', () => {
    const r = useRupiahInput({ allowNegative: true })
    r.model.value = '-150000'
    expect(r.text.value).toBe('-150.000')
    expect(r.value()).toBe(-150000)
    r.model.value = '-'
    expect(r.text.value).toBe('-')
    expect(r.value()).toBeNull()
    r.setValue(-2500)
    expect(r.text.value).toBe('-2.500')
  })

  it('without allowNegative a minus is dropped', () => {
    const r = useRupiahInput()
    r.model.value = '-150000'
    expect(r.value()).toBe(150000)
  })

  it('calls onChange whenever the user edits', () => {
    const onChange = vi.fn()
    const r = useRupiahInput({ onChange })
    r.model.value = '1'
    expect(onChange).toHaveBeenCalledTimes(1)
  })
})

describe('useRupiahInput caret', () => {
  const Field = defineComponent({
    components: { AppInput },
    setup() {
      const amount = useRupiahInput()
      amount.setValue(3483243)
      return { amount }
    },
    template: `<AppInput v-model="amount.model.value" data-test="f" @input.capture="amount.onInput" />`,
  })

  async function mountField() {
    const w = mount(Field, { attachTo: document.body })
    const el = w.find('input').element as HTMLInputElement
    el.focus()
    await nextTick()
    return { w, el }
  }

  /** Simulates the browser: change the value, put the caret, fire `input`. */
  async function edit(el: HTMLInputElement, value: string, caret: number, inputType: string) {
    el.value = value
    el.setSelectionRange(caret, caret)
    el.dispatchEvent(new InputEvent('input', { inputType, bubbles: true }))
    await nextTick()
    await nextTick()
  }

  it('keeps the caret in the middle when a digit is deleted there', async () => {
    const { w, el } = await mountField()
    expect(el.value).toBe('3.483.243')
    // Caret after "3.48", backspace removes the 8.
    await edit(el, '3.43.243', 3, 'deleteContentBackward')
    expect(el.value).toBe('343.243')
    expect(el.selectionStart).toBe(2) // after "34"
    w.unmount()
  })

  it('keeps the caret in the middle when a digit is typed there', async () => {
    const { w, el } = await mountField()
    // Type 9 after "3.4".
    await edit(el, '3.4983.243', 4, 'insertText')
    expect(el.value).toBe('34.983.243')
    expect(el.selectionStart).toBe(4) // after "34.9"
    w.unmount()
  })

  it('backspace on a separator deletes the digit before it', async () => {
    const { w, el } = await mountField()
    // Caret after "3.", backspace removes the dot.
    await edit(el, '3483.243', 1, 'deleteContentBackward')
    expect(el.value).toBe('483.243')
    expect(el.selectionStart).toBe(0)
    w.unmount()
  })

  it('forward delete on a separator deletes the digit after it', async () => {
    const { w, el } = await mountField()
    // Caret before the first dot, Delete removes it.
    await edit(el, '3483.243', 1, 'deleteContentForward')
    expect(el.value).toBe('383.243')
    expect(el.selectionStart).toBe(1)
    w.unmount()
  })

  it('the caret is set again on the next task (Android keyboards)', async () => {
    vi.useFakeTimers()
    const { w, el } = await mountField()
    await edit(el, '3.43.243', 3, 'deleteContentBackward')
    el.setSelectionRange(el.value.length, el.value.length) // the keyboard moves it
    vi.runAllTimers()
    expect(el.selectionStart).toBe(2)
    vi.useRealTimers()
    w.unmount()
  })
})

describe('useRupiahInput caret, more cases', () => {
  it('backspace on the dot in the middle deletes the digit before it', async () => {
    const Field = defineComponent({
      components: { AppInput },
      setup() {
        const amount = useRupiahInput()
        amount.setValue(3483243)
        return { amount }
      },
      template: `<AppInput v-model="amount.model.value" @input.capture="amount.onInput" />`,
    })
    const w = mount(Field, { attachTo: document.body })
    const el = w.find('input').element as HTMLInputElement
    el.focus()
    // "3.483.|243": backspace removes the second dot.
    el.value = '3.483243'
    el.setSelectionRange(5, 5)
    el.dispatchEvent(new InputEvent('input', { inputType: 'deleteContentBackward' }))
    await nextTick()
    expect(el.value).toBe('348.243')
    expect(el.selectionStart).toBe(3) // after "348"
    w.unmount()
  })
})
