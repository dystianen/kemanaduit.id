import { ref } from 'vue'
import { api } from '@/shared/api/client'
import { detectIos } from '@/shared/lib/useInstallPrompt'

/**
 * Web Push on this device: the browser subscription (with the server's VAPID key) and its copy
 * on the server, which sends the daily reminder and budget alerts to it.
 */

export type PushState =
  /** Not configured on the server, or this browser has no Push API. */
  | 'unsupported'
  /** iPhone/iPad in Safari: push only works in the app added to the Home Screen. */
  | 'needs-install'
  /** The user blocked notifications for this site. */
  | 'denied'
  | 'off'
  | 'on'

const pushApi = {
  subscribe: (sub: PushSubscriptionJSON) => api<void>('POST', '/me/push', sub),
  unsubscribe: (endpoint: string) => api<void>('POST', '/me/push/unsubscribe', { endpoint }),
  test: () => api<{ sent: number }>('POST', '/me/push/test'),
}

export function hasPushApi(): boolean {
  return (
    typeof window !== 'undefined' &&
    'serviceWorker' in navigator &&
    'PushManager' in window &&
    'Notification' in window
  )
}

function isStandalone(): boolean {
  const nav = navigator as Navigator & { standalone?: boolean }
  return (
    Boolean(window.matchMedia?.('(display-mode: standalone)').matches) || nav.standalone === true
  )
}

/** Base64url (VAPID public key) to the bytes `applicationServerKey` wants. */
export function urlBase64ToBytes(value: string): Uint8Array<ArrayBuffer> {
  const padded =
    value.replace(/-/g, '+').replace(/_/g, '/') + '='.repeat((4 - (value.length % 4)) % 4)
  const raw = atob(padded)
  const out = new Uint8Array(new ArrayBuffer(raw.length))
  for (let i = 0; i < raw.length; i++) out[i] = raw.charCodeAt(i)
  return out
}

/** The service worker registration, or null when none becomes active in time (e.g. dev server). */
async function registration(timeoutMs = 8000): Promise<ServiceWorkerRegistration | null> {
  const timeout = new Promise<null>((resolve) => setTimeout(() => resolve(null), timeoutMs))
  return Promise.race([navigator.serviceWorker.ready, timeout])
}

async function currentSubscription(): Promise<PushSubscription | null> {
  const reg = await registration(3000)
  return reg ? reg.pushManager.getSubscription() : null
}

export class PushError extends Error {}

export function usePush(publicKey: () => string | null | undefined) {
  const state = ref<PushState>('unsupported')
  const busy = ref(false)

  async function refresh() {
    if (!publicKey() || !hasPushApi()) {
      state.value =
        publicKey() && detectIos(navigator.userAgent, navigator.maxTouchPoints) && !isStandalone()
          ? 'needs-install'
          : 'unsupported'
      return
    }
    if (Notification.permission === 'denied') {
      state.value = 'denied'
      return
    }
    const sub = Notification.permission === 'granted' ? await currentSubscription() : null
    state.value = sub ? 'on' : 'off'
  }

  /** Asks for permission (must run from a tap), subscribes and saves it on the server. */
  async function enable() {
    const key = publicKey()
    if (!key || busy.value) return
    busy.value = true
    try {
      const permission = await Notification.requestPermission()
      if (permission !== 'granted') {
        state.value = permission === 'denied' ? 'denied' : 'off'
        return
      }
      const reg = await registration()
      if (!reg) throw new PushError('no service worker')
      const options = { userVisibleOnly: true, applicationServerKey: urlBase64ToBytes(key) }
      let sub: PushSubscription
      try {
        sub = await reg.pushManager.subscribe(options)
      } catch {
        // Subscribed earlier with another server key: replace it.
        await (await reg.pushManager.getSubscription())?.unsubscribe()
        sub = await reg.pushManager.subscribe(options)
      }
      await pushApi.subscribe(sub.toJSON())
      state.value = 'on'
    } finally {
      busy.value = false
    }
  }

  async function disable() {
    if (busy.value) return
    busy.value = true
    try {
      const sub = await currentSubscription()
      if (sub) {
        await pushApi.unsubscribe(sub.endpoint)
        await sub.unsubscribe()
      }
      state.value = 'off'
    } finally {
      busy.value = false
    }
  }

  return { state, busy, refresh, enable, disable, test: pushApi.test }
}

/**
 * On app start: if this device already has a subscription, send it again so the server has it
 * for the account signed in now (it may have changed). Never asks for permission.
 */
export async function syncPushSubscription(publicKey: string | null | undefined): Promise<void> {
  if (!publicKey || !hasPushApi() || Notification.permission !== 'granted') return
  try {
    const sub = await currentSubscription()
    if (sub) await pushApi.subscribe(sub.toJSON())
  } catch {
    // Offline or not configured: the next start tries again.
  }
}
