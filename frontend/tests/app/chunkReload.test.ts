import { describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import {
  RELOAD_FLAG,
  claimReload,
  clearReloadFlag,
  installChunkReload,
  isChunkLoadError,
} from '@/app/chunkReload'

function memoryStorage() {
  const data = new Map<string, string>()
  return {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => void data.set(k, v),
    removeItem: (k: string) => void data.delete(k),
    data,
  }
}

function fakeWindow() {
  const listeners: ((e: Event) => void)[] = []
  return {
    sessionStorage: memoryStorage(),
    location: { reload: vi.fn(), assign: vi.fn() },
    addEventListener: (_type: 'vite:preloadError', l: (e: Event) => void) => listeners.push(l),
    fire() {
      const e = new Event('vite:preloadError', { cancelable: true })
      listeners.forEach((l) => l(e))
      return e
    },
  }
}

const chunkError = () => new TypeError('Failed to fetch dynamically imported module: /assets/x.js')

function makeRouter() {
  const Ok = { template: '<div />' }
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: Ok },
      { path: '/broken', component: () => Promise.reject(chunkError()) },
      { path: '/boom', component: () => Promise.reject(new Error('bug')) },
    ],
  })
}

describe('reload guard', () => {
  it('allows one reload until the flag is cleared', () => {
    const s = memoryStorage()
    expect(claimReload(s)).toBe(true)
    expect(s.data.has(RELOAD_FLAG)).toBe(true)
    expect(claimReload(s)).toBe(false)
    clearReloadFlag(s)
    expect(claimReload(s)).toBe(true)
  })

  it('never reloads when storage throws', () => {
    const s = {
      getItem: () => {
        throw new Error('denied')
      },
      setItem: () => {},
      removeItem: () => {},
    }
    expect(claimReload(s)).toBe(false)
  })

  it('recognises chunk load errors only', () => {
    expect(isChunkLoadError(chunkError())).toBe(true)
    expect(isChunkLoadError(new TypeError('Importing a module script failed.'))).toBe(true)
    expect(isChunkLoadError(new Error('bug'))).toBe(false)
    expect(isChunkLoadError('Failed to fetch dynamically imported module')).toBe(false)
  })
})

describe('installChunkReload', () => {
  it('reloads once on vite:preloadError', () => {
    const win = fakeWindow()
    installChunkReload(makeRouter(), win)
    expect(win.fire().defaultPrevented).toBe(true)
    expect(win.fire().defaultPrevented).toBe(false)
    expect(win.location.reload).toHaveBeenCalledTimes(1)
  })

  it('navigates to the target once when a lazy route fails, and clears after start', async () => {
    const win = fakeWindow()
    const router = makeRouter()
    installChunkReload(router, win)
    await router.push('/')
    await router.isReady()
    await Promise.resolve()
    expect(win.sessionStorage.data.has(RELOAD_FLAG)).toBe(false)

    await router.push('/broken').catch(() => {})
    expect(win.location.assign).toHaveBeenCalledWith('/broken')
    await router.push('/broken').catch(() => {})
    expect(win.location.assign).toHaveBeenCalledTimes(1)
  })

  it('keeps the flag when the first navigation fails (no reload loop)', async () => {
    const win = fakeWindow()
    win.sessionStorage.setItem(RELOAD_FLAG, '1')
    const router = makeRouter()
    installChunkReload(router, win)
    await router.push('/broken').catch(() => {})
    await Promise.resolve()
    expect(win.location.assign).not.toHaveBeenCalled()
    expect(win.sessionStorage.data.has(RELOAD_FLAG)).toBe(true)
  })

  it('ignores other navigation errors', async () => {
    const win = fakeWindow()
    const router = makeRouter()
    installChunkReload(router, win)
    await router.push('/boom').catch(() => {})
    expect(win.location.assign).not.toHaveBeenCalled()
  })
})
