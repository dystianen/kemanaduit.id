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

describe('Modal swipe down to close', () => {
  afterEach(() => {
    document.body.innerHTML = ''
    vi.unstubAllGlobals()
    vi.useRealTimers()
  })

  /** Phone width: the sheet layout. */
  const phone = () =>
    vi.stubGlobal(
      'matchMedia',
      (q: string) => ({ matches: q.includes('width < 48rem'), media: q }) as MediaQueryList,
    )

  function touch(el: Element, type: string, y: number, timeStamp: number, x = 100) {
    const e = new Event(type, { bubbles: true, cancelable: true })
    const t = [{ clientX: x, clientY: y }]
    Object.defineProperty(e, 'touches', { value: type === 'touchend' ? [] : t })
    Object.defineProperty(e, 'timeStamp', { value: timeStamp })
    el.dispatchEvent(e)
    return e
  }

  async function openHost() {
    const w = mount(Host, { attachTo: document.body })
    await w.find('#opener').trigger('click')
    await nextTick()
    const panel = document.querySelector<HTMLElement>('[data-test="modal-panel"]')!
    const handle = panel.firstElementChild!
    return { w, panel, handle }
  }

  it('a long drag down closes the sheet', async () => {
    phone()
    vi.useFakeTimers()
    const { w, panel, handle } = await openHost()
    touch(handle, 'touchstart', 100, 0)
    const move = touch(handle, 'touchmove', 180, 400)
    expect(move.defaultPrevented).toBe(true)
    expect(panel.style.transform).toBe('translateY(80px)')
    touch(handle, 'touchmove', 300, 800)
    touch(handle, 'touchend', 300, 900)
    vi.runAllTimers()
    await nextTick()
    expect((w.vm as unknown as { closes: number }).closes).toBe(1)
    w.unmount()
  })

  it('a short slow drag snaps back', async () => {
    phone()
    vi.useFakeTimers()
    const { w, panel, handle } = await openHost()
    touch(handle, 'touchstart', 100, 0)
    touch(handle, 'touchmove', 150, 500)
    touch(handle, 'touchend', 150, 1000)
    vi.runAllTimers()
    expect((w.vm as unknown as { closes: number }).closes).toBe(0)
    expect(panel.style.transform).toBe('')
    w.unmount()
  })

  it('a quick flick closes even when short', async () => {
    phone()
    vi.useFakeTimers()
    const { w, handle } = await openHost()
    touch(handle, 'touchstart', 100, 0)
    touch(handle, 'touchmove', 160, 40)
    touch(handle, 'touchend', 160, 60)
    vi.runAllTimers()
    expect((w.vm as unknown as { closes: number }).closes).toBe(1)
    w.unmount()
  })

  it('ignores upward and sideways drags, text fields and desktop', async () => {
    phone()
    vi.useFakeTimers()
    const { w, panel, handle } = await openHost()
    touch(handle, 'touchstart', 300, 0)
    expect(touch(handle, 'touchmove', 100, 100).defaultPrevented).toBe(false)
    touch(handle, 'touchend', 100, 200)
    touch(handle, 'touchstart', 100, 0, 100)
    touch(handle, 'touchmove', 130, 100, 300)
    touch(handle, 'touchend', 130, 200, 300)
    const input = document.getElementById('first')!
    touch(input, 'touchstart', 100, 0)
    touch(input, 'touchmove', 400, 100)
    touch(input, 'touchend', 400, 200)
    vi.runAllTimers()
    expect(panel.style.transform).toBe('')
    expect((w.vm as unknown as { closes: number }).closes).toBe(0)
    w.unmount()

    vi.stubGlobal('matchMedia', (q: string) => ({ matches: false, media: q }) as MediaQueryList)
    const desk = await openHost()
    touch(desk.handle, 'touchstart', 100, 0)
    touch(desk.handle, 'touchmove', 400, 100)
    touch(desk.handle, 'touchend', 400, 200)
    vi.runAllTimers()
    expect((desk.w.vm as unknown as { closes: number }).closes).toBe(0)
    desk.w.unmount()
  })

  it('in the scrolled body it scrolls instead of dragging', async () => {
    phone()
    const { w, panel } = await openHost()
    const scroller = panel.querySelector<HTMLElement>('.overflow-y-auto')!
    scroller.scrollTop = 50
    Object.defineProperty(scroller, 'scrollTop', { value: 50, configurable: true })
    const btn = document.getElementById('second')!
    touch(btn, 'touchstart', 100, 0)
    expect(touch(btn, 'touchmove', 300, 100).defaultPrevented).toBe(false)
    expect(panel.style.transform).toBe('')
    w.unmount()
  })
})
