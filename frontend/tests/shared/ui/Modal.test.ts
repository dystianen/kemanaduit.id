import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { defineComponent, h, nextTick, ref } from 'vue'
import Modal from '@/shared/ui/Modal.vue'

const Host = defineComponent({
  setup() {
    const open = ref(false)
    const closes = ref(0)
    return { open, closes }
  },
  render() {
    return [
      h('button', { id: 'opener', onClick: () => (this.open = true) }, 'open'),
      h(
        Modal,
        {
          open: this.open,
          title: 'Judul',
          onClose: () => {
            this.closes++
            this.open = false
          },
        },
        () => [h('input', { id: 'first' }), h('button', { id: 'second' }, 'ok')],
      ),
    ]
  },
})

describe('Modal', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('moves focus to the first focusable element inside when opened', async () => {
    const w = mount(Host, { attachTo: document.body })
    ;(document.getElementById('opener') as HTMLButtonElement).focus()

    await w.find('#opener').trigger('click')
    await nextTick()
    await nextTick()

    expect(document.activeElement?.id).toBe('first')
    w.unmount()
  })

  it('emits close on Escape', async () => {
    const w = mount(Host, { attachTo: document.body })
    await w.find('#opener').trigger('click')
    await nextTick()

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await nextTick()

    expect(w.vm.closes).toBe(1)
    expect(document.querySelector('[role="dialog"]')).toBeNull()
    w.unmount()
  })

  it('traps Tab inside the dialog', async () => {
    const w = mount(Host, { attachTo: document.body })
    await w.find('#opener').trigger('click')
    await nextTick()
    await nextTick()

    const dialog = document.querySelector('[role="dialog"]') as HTMLElement
    const focusables = dialog.querySelectorAll<HTMLElement>('input, button')
    const last = focusables[focusables.length - 1]
    last.focus()
    const ev = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    last.dispatchEvent(ev)

    expect(ev.defaultPrevented).toBe(true)
    expect(document.activeElement).toBe(focusables[0])
    w.unmount()
  })

  it('restores focus to the opener after closing', async () => {
    const w = mount(Host, { attachTo: document.body })
    const opener = document.getElementById('opener') as HTMLButtonElement
    opener.focus()
    await w.find('#opener').trigger('click')
    await nextTick()
    await nextTick()

    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await nextTick()
    await nextTick()

    expect(document.activeElement).toBe(opener)
    w.unmount()
  })
})
