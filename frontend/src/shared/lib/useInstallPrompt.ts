import { computed, readonly, ref, shallowRef, type ComputedRef, type Ref } from 'vue'

/** Chromium's install prompt event (not in lib.dom). */
export interface BeforeInstallPromptEvent extends Event {
  prompt(): Promise<void>
  readonly userChoice: Promise<{ outcome: 'accepted' | 'dismissed'; platform: string }>
}

export type InstallOutcome = 'accepted' | 'dismissed' | 'unavailable'

/** The parts of `window` the install prompt needs (a fake one in tests). */
export interface InstallWindow {
  addEventListener(type: string, listener: (e: Event) => void): void
  matchMedia?: (query: string) => Pick<MediaQueryList, 'matches'> & {
    addEventListener?: (type: 'change', l: (e: { matches: boolean }) => void) => void
  }
  navigator: { userAgent: string; maxTouchPoints?: number; standalone?: boolean }
  isSecureContext?: boolean
}

export interface InstallPrompt {
  /** The browser offered an install prompt and the app isn't installed yet. */
  canInstall: ComputedRef<boolean>
  /** Installed during this visit (appinstalled / accepted prompt). */
  installed: Readonly<Ref<boolean>>
  /** Running as the installed app (display-mode standalone, or iOS home-screen web app). */
  isStandalone: Readonly<Ref<boolean>>
  /** iPhone/iPad: no prompt API, installs via Share → Add to Home Screen. */
  isIos: boolean
  /** Install needs HTTPS (or localhost). */
  isSecure: boolean
  install(): Promise<InstallOutcome>
}

/** iPhone/iPod/iPad, including iPadOS which reports itself as a Mac with touch. */
export function detectIos(userAgent: string, maxTouchPoints = 0): boolean {
  return /iPad|iPhone|iPod/.test(userAgent) || (/Macintosh/.test(userAgent) && maxTouchPoints > 1)
}

export function createInstallPrompt(win: InstallWindow): InstallPrompt {
  const deferred = shallowRef<BeforeInstallPromptEvent | null>(null)
  const installed = ref(false)

  const mq = win.matchMedia?.('(display-mode: standalone)')
  const isStandalone = ref(Boolean(mq?.matches) || win.navigator.standalone === true)
  mq?.addEventListener?.('change', (e) => (isStandalone.value = e.matches))

  win.addEventListener('beforeinstallprompt', (e) => {
    // Keep Chrome's mini-infobar away; we offer install from our own UI.
    e.preventDefault()
    deferred.value = e as BeforeInstallPromptEvent
  })
  win.addEventListener('appinstalled', () => {
    installed.value = true
    deferred.value = null
  })

  async function install(): Promise<InstallOutcome> {
    const event = deferred.value
    if (!event) return 'unavailable'
    // A prompt event can only be used once.
    deferred.value = null
    await event.prompt()
    const { outcome } = await event.userChoice
    if (outcome === 'accepted') installed.value = true
    return outcome
  }

  return {
    canInstall: computed(() => deferred.value !== null && !installed.value && !isStandalone.value),
    installed: readonly(installed),
    isStandalone: readonly(isStandalone),
    isIos: detectIos(win.navigator.userAgent, win.navigator.maxTouchPoints),
    isSecure: win.isSecureContext !== false,
    install,
  }
}

let instance: InstallPrompt | null = null

/**
 * Starts listening for `beforeinstallprompt`. Called from main.ts before the app mounts, since
 * the browser fires it once, early, and Settings may not be open yet.
 */
export function captureInstallPrompt(win: InstallWindow = window): InstallPrompt {
  instance ??= createInstallPrompt(win)
  return instance
}

/** App-wide install state (see `captureInstallPrompt`). */
export function useInstallPrompt(): InstallPrompt {
  return captureInstallPrompt()
}
