import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { computed, ref } from 'vue'
import type { InstallOutcome, InstallPrompt } from '@/shared/lib/useInstallPrompt'

const state = {
  deferred: ref(false),
  installed: ref(false),
  standalone: ref(false),
  isIos: false,
  isSecure: true,
  install: vi.fn<() => Promise<InstallOutcome>>(),
}

vi.mock('@/shared/lib/useInstallPrompt', () => ({
  useInstallPrompt: (): InstallPrompt => ({
    canInstall: computed(
      () => state.deferred.value && !state.installed.value && !state.standalone.value,
    ),
    installed: state.installed,
    isStandalone: state.standalone,
    isIos: state.isIos,
    isSecure: state.isSecure,
    install: state.install,
  }),
}))

const { default: InstallAppCard } =
  await import('@/features/settings/components/InstallAppCard.vue')

const has = (w: ReturnType<typeof mount>, t: string) => w.find(`[data-test="${t}"]`).exists()

describe('InstallAppCard', () => {
  beforeEach(() => {
    state.deferred.value = false
    state.installed.value = false
    state.standalone.value = false
    state.isIos = false
    state.isSecure = true
    state.install.mockReset()
  })

  it('shows the install button when the browser offers a prompt, and installs on click', async () => {
    state.deferred.value = true
    state.install.mockImplementation(async () => {
      state.installed.value = true
      return 'accepted'
    })
    const w = mount(InstallAppCard)
    expect(w.text()).toContain('Install Aplikasi')
    expect(w.find('[data-test="install-prompt"]').text()).toContain(
      'Pasang Kemanaduit di layar utama supaya bisa dibuka seperti aplikasi, tanpa browser.',
    )
    const button = w.find('[data-test="install-button"]')
    expect(button.text()).toContain('Install Kemanaduit')
    await button.trigger('click')
    await flushPromises()
    expect(state.install).toHaveBeenCalledOnce()
    expect(has(w, 'install-installed')).toBe(true)
  })

  it('says the app is installed when running standalone', () => {
    state.standalone.value = true
    state.deferred.value = true
    const w = mount(InstallAppCard)
    expect(w.find('[data-test="install-installed"]').text()).toBe(
      'Kemanaduit sudah terpasang di perangkat ini.',
    )
    expect(has(w, 'install-button')).toBe(false)
  })

  it('shows the Share → Add to Home Screen steps on iOS', () => {
    state.isIos = true
    const w = mount(InstallAppCard)
    const steps = w.find('[data-test="install-ios"]').text()
    expect(steps).toContain('Tap tombol Share (kotak dengan panah ke atas) di Safari')
    expect(steps).toContain('Add to Home Screen')
    expect(steps).toContain("Tap 'Add'")
    expect(has(w, 'install-button')).toBe(false)
  })

  it('explains the HTTPS requirement in an insecure context', () => {
    state.isSecure = false
    const w = mount(InstallAppCard)
    expect(w.find('[data-test="install-insecure"]').text()).toBe(
      'Install hanya tersedia lewat alamat HTTPS. Buka Kemanaduit dari domain https atau localhost.',
    )
  })

  it('falls back to a browser hint when no prompt is offered on HTTPS', () => {
    const w = mount(InstallAppCard)
    expect(has(w, 'install-unsupported')).toBe(true)
  })
})
