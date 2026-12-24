import { describe, expect, it, vi } from 'vitest'
import { createInstallPrompt, detectIos, type InstallWindow } from '@/shared/lib/useInstallPrompt'

const ANDROID =
  'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36'
const IPHONE =
  'Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1'
const IPADOS =
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15'

interface FakeOptions {
  ua?: string
  maxTouchPoints?: number
  standalone?: boolean
  iosStandalone?: boolean
  secure?: boolean
  noMatchMedia?: boolean
}

function fakeWindow(o: FakeOptions = {}) {
  const target = new EventTarget()
  let mqListener: ((e: { matches: boolean }) => void) | null = null
  const matchMedia = vi.fn((query: string) => ({
    matches: query === '(display-mode: standalone)' && o.standalone === true,
    addEventListener: (_t: 'change', l: (e: { matches: boolean }) => void) => (mqListener = l),
  }))
  const win: InstallWindow = {
    addEventListener: (type, l) => target.addEventListener(type, l),
    matchMedia: o.noMatchMedia ? undefined : matchMedia,
    navigator: {
      userAgent: o.ua ?? ANDROID,
      maxTouchPoints: o.maxTouchPoints ?? 0,
      standalone: o.iosStandalone,
    },
    isSecureContext: o.secure ?? true,
  }
  return {
    win,
    matchMedia,
    dispatch: (e: Event) => target.dispatchEvent(e),
    setStandalone: (matches: boolean) => mqListener?.({ matches }),
  }
}

function promptEvent(outcome: 'accepted' | 'dismissed' = 'accepted') {
  const e = new Event('beforeinstallprompt', { cancelable: true })
  const prompt = vi.fn(async () => {})
  Object.assign(e, { prompt, userChoice: Promise.resolve({ outcome, platform: 'web' }) })
  return { e, prompt }
}

describe('useInstallPrompt', () => {
  it('captures beforeinstallprompt (preventDefault) and exposes canInstall', () => {
    const f = fakeWindow()
    const pwa = createInstallPrompt(f.win)
    expect(pwa.canInstall.value).toBe(false)
    const { e } = promptEvent()
    f.dispatch(e)
    expect(e.defaultPrevented).toBe(true)
    expect(pwa.canInstall.value).toBe(true)
    expect(pwa.isIos).toBe(false)
    expect(pwa.isStandalone.value).toBe(false)
  })

  it('install() shows the stored prompt once and marks the app installed on accept', async () => {
    const f = fakeWindow()
    const pwa = createInstallPrompt(f.win)
    const { e, prompt } = promptEvent('accepted')
    f.dispatch(e)
    await expect(pwa.install()).resolves.toBe('accepted')
    expect(prompt).toHaveBeenCalledOnce()
    expect(pwa.installed.value).toBe(true)
    expect(pwa.canInstall.value).toBe(false)
    await expect(pwa.install()).resolves.toBe('unavailable')
  })

  it('a dismissed prompt is used up and does not mark the app installed', async () => {
    const f = fakeWindow()
    const pwa = createInstallPrompt(f.win)
    f.dispatch(promptEvent('dismissed').e)
    await expect(pwa.install()).resolves.toBe('dismissed')
    expect(pwa.installed.value).toBe(false)
    expect(pwa.canInstall.value).toBe(false)
  })

  it('install() without a prompt is unavailable', async () => {
    const pwa = createInstallPrompt(fakeWindow().win)
    await expect(pwa.install()).resolves.toBe('unavailable')
  })

  it('appinstalled marks the app installed and drops the prompt', () => {
    const f = fakeWindow()
    const pwa = createInstallPrompt(f.win)
    f.dispatch(promptEvent().e)
    f.dispatch(new Event('appinstalled'))
    expect(pwa.installed.value).toBe(true)
    expect(pwa.canInstall.value).toBe(false)
  })

  it('detects standalone display mode (and follows changes)', () => {
    const f = fakeWindow({ standalone: true })
    const pwa = createInstallPrompt(f.win)
    expect(f.matchMedia).toHaveBeenCalledWith('(display-mode: standalone)')
    expect(pwa.isStandalone.value).toBe(true)
    f.dispatch(promptEvent().e)
    expect(pwa.canInstall.value).toBe(false)
    f.setStandalone(false)
    expect(pwa.isStandalone.value).toBe(false)
  })

  it('treats navigator.standalone (iOS home-screen app) as standalone', () => {
    const pwa = createInstallPrompt(fakeWindow({ ua: IPHONE, iosStandalone: true }).win)
    expect(pwa.isStandalone.value).toBe(true)
  })

  it('detects iOS, including iPadOS posing as a Mac', () => {
    expect(createInstallPrompt(fakeWindow({ ua: IPHONE }).win).isIos).toBe(true)
    expect(detectIos(IPADOS, 5)).toBe(true)
    expect(detectIos(IPADOS, 0)).toBe(false)
    expect(detectIos(ANDROID, 5)).toBe(false)
  })

  it('reports an insecure context and survives a missing matchMedia', () => {
    const pwa = createInstallPrompt(fakeWindow({ secure: false, noMatchMedia: true }).win)
    expect(pwa.isSecure).toBe(false)
    expect(pwa.isStandalone.value).toBe(false)
  })
})
