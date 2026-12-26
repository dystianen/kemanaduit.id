import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { syncPushSubscription, urlBase64ToBytes, usePush } from '@/features/settings/lib/push'

const json = (body: unknown, status = 200) =>
  new Response(body === null ? null : JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  })

const subJson = {
  endpoint: 'https://push.example/abc',
  keys: { p256dh: 'BPk', auth: 'au' },
}

function fakeBrowser(permission: NotificationPermission, existing = false) {
  let current: {
    endpoint: string
    toJSON: () => unknown
    unsubscribe: () => Promise<boolean>
  } | null = null
  const makeSub = () => ({
    endpoint: subJson.endpoint,
    toJSON: () => subJson,
    unsubscribe: vi.fn(async () => {
      current = null
      return true
    }),
  })
  if (existing) current = makeSub()
  const pushManager = {
    getSubscription: vi.fn(async () => current),
    subscribe: vi.fn(async () => (current = makeSub())),
  }
  const Notification = { permission, requestPermission: vi.fn(async () => 'granted') }
  vi.stubGlobal('Notification', Notification)
  vi.stubGlobal('PushManager', function PushManager() {})
  Object.defineProperty(navigator, 'serviceWorker', {
    configurable: true,
    value: { ready: Promise.resolve({ pushManager }) },
  })
  return { pushManager, Notification }
}

describe('web push', () => {
  const fetchMock = vi.fn<typeof fetch>()
  beforeEach(() => vi.stubGlobal('fetch', fetchMock))
  afterEach(() => {
    fetchMock.mockReset()
    vi.unstubAllGlobals()
    Reflect.deleteProperty(navigator, 'serviceWorker')
  })

  it('decodes the base64url VAPID key', () => {
    expect(Array.from(urlBase64ToBytes('AQID_-8'))).toEqual([1, 2, 3, 255, 239])
  })

  it('is unsupported without a server key', async () => {
    fakeBrowser('default')
    const p = usePush(() => null)
    await p.refresh()
    expect(p.state.value).toBe('unsupported')
  })

  it('enable asks permission, subscribes with the server key and saves it', async () => {
    const { pushManager, Notification } = fakeBrowser('default')
    fetchMock.mockResolvedValue(json(null, 204))
    const p = usePush(() => 'AQID')
    await p.refresh()
    expect(p.state.value).toBe('off')

    await p.enable()
    expect(Notification.requestPermission).toHaveBeenCalled()
    const opts = pushManager.subscribe.mock.calls[0] as unknown as [
      { userVisibleOnly: boolean; applicationServerKey: Uint8Array },
    ]
    expect(opts[0].userVisibleOnly).toBe(true)
    expect(Array.from(opts[0].applicationServerKey)).toEqual([1, 2, 3])
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/me/push')
    expect(init?.method).toBe('POST')
    expect(JSON.parse(String(init?.body))).toEqual(subJson)
    expect(p.state.value).toBe('on')
  })

  it('shows blocked notifications as denied', async () => {
    fakeBrowser('denied')
    const p = usePush(() => 'AQID')
    await p.refresh()
    expect(p.state.value).toBe('denied')
  })

  it('disable removes it on the server and in the browser', async () => {
    fakeBrowser('granted', true)
    fetchMock.mockResolvedValue(json(null, 204))
    const p = usePush(() => 'AQID')
    await p.refresh()
    expect(p.state.value).toBe('on')

    await p.disable()
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/me/push/unsubscribe')
    expect(init?.method).toBe('POST')
    expect(JSON.parse(String(init?.body))).toEqual({ endpoint: subJson.endpoint })
    expect(p.state.value).toBe('off')
  })

  it('sync re-sends an existing subscription but never asks for permission', async () => {
    const { Notification } = fakeBrowser('granted', true)
    fetchMock.mockResolvedValue(json(null, 204))
    await syncPushSubscription('AQID')
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(Notification.requestPermission).not.toHaveBeenCalled()

    fetchMock.mockClear()
    fakeBrowser('default')
    await syncPushSubscription('AQID')
    expect(fetchMock).not.toHaveBeenCalled()
  })
})
