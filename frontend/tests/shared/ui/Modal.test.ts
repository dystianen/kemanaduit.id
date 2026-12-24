/* eslint-disable vue/one-component-per-file -- test hosts are tiny inline components */
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, ref } from 'vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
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

  it('on touch devices focuses the dialog itself, so no keyboard pops up mid-slide', async () => {
    vi.stubGlobal('matchMedia', (q: string) => ({ matches: q === '(pointer: coarse)' }))
    const w = mount(Host, { attachTo: document.body })
    await w.find('#opener').trigger('click')
    await nextTick()
    await nextTick()

    expect(document.activeElement?.getAttribute('role')).toBe('dialog')
    w.unmount()
    vi.unstubAllGlobals()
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

const Nested = defineComponent({
  setup() {
    const outer = ref(true)
    const inner = ref(false)
    return { outer, inner }
  },
  render() {
    return [
      h(Modal, { open: this.outer, title: 'Luar', onClose: () => (this.outer = false) }, () => [
        h('input', { id: 'outer-input' }),
        h('button', { id: 'open-inner', onClick: () => (this.inner = true) }, 'hapus'),
      ]),
      h(ConfirmDialog, {
        open: this.inner,
        title: 'Yakin?',
        onCancel: () => (this.inner = false),
        onConfirm: () => (this.inner = false),
      }),
    ]
  },
})

const esc = () =>
  document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))

describe('Modal stacking', () => {
  afterEach(() => {
    document.body.innerHTML = ''
    document.body.style.overflow = ''
  })

  it('Esc closes only the top dialog; body stays locked until both close', async () => {
    const w = mount(Nested, { attachTo: document.body })
    await nextTick()
    expect(document.body.style.overflow).toBe('hidden')

    ;(document.getElementById('open-inner') as HTMLButtonElement).click()
    await nextTick()
    await nextTick()
    expect(document.querySelectorAll('[role="dialog"]')).toHaveLength(2)

    esc()
    await nextTick()
    expect(w.vm.inner).toBe(false)
    expect(w.vm.outer).toBe(true)
    expect(document.querySelectorAll('[role="dialog"]')).toHaveLength(1)
    expect(document.body.style.overflow).toBe('hidden')

    esc()
    await nextTick()
    expect(w.vm.outer).toBe(false)
    expect(document.body.style.overflow).toBe('')
    w.unmount()
  })

  it('Tab cycles inside the top dialog only', async () => {
    const w = mount(Nested, { attachTo: document.body })
    await nextTick()
    ;(document.getElementById('open-inner') as HTMLButtonElement).click()
    await nextTick()
    await nextTick()

    const dialogs = document.querySelectorAll<HTMLElement>('[role="dialog"]')
    const top = dialogs[dialogs.length - 1]
    const items = top.querySelectorAll<HTMLElement>('button')
    // Second-to-last control: Tab must move forward normally, not be pulled elsewhere.
    items[0].focus()
    const ev = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    items[0].dispatchEvent(ev)
    expect(ev.defaultPrevented).toBe(false)

    const last = items[items.length - 1]
    last.focus()
    const wrap = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    last.dispatchEvent(wrap)
    expect(wrap.defaultPrevented).toBe(true)
    expect(document.activeElement).toBe(items[0])
    w.unmount()
  })
})
