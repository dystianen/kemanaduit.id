import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import Toast from '@/shared/ui/Toast.vue'
import { useToast } from '@/shared/ui/useToast'

describe('Toast', () => {
  const t = useToast()
  afterEach(() => t.toasts.value.forEach((x) => t.dismiss(x.id)))

  it('announces errors with role=alert and others politely', async () => {
    const w = mount(Toast)
    t.error('Gagal menyimpan')
    t.success('Tersimpan')
    await nextTick()

    const items = w.findAll('[data-toast]')
    expect(items).toHaveLength(2)
    expect(items[0].attributes('role')).toBe('alert')
    expect(items[1].attributes('role')).toBe('status')
  })
})
