import type { Router } from 'vue-router'

/**
 * After a redeploy the old hashed chunks are gone, so lazy routes fail to load.
 * Reload once to pick up the new index.html; a sessionStorage flag stops loops
 * and is cleared again once the app has started successfully.
 */
export const RELOAD_FLAG = 'ct:chunk-reload'

type FlagStorage = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>

/** True the first time (and sets the flag); false while the flag is set. */
export function claimReload(storage: FlagStorage): boolean {
  try {
    if (storage.getItem(RELOAD_FLAG)) return false
    storage.setItem(RELOAD_FLAG, String(Date.now()))
    return true
  } catch {
    // Storage disabled: never reload, or we could loop.
    return false
  }
}

export function clearReloadFlag(storage: FlagStorage): void {
  try {
    storage.removeItem(RELOAD_FLAG)
  } catch {
    // ignore
  }
}

const CHUNK_ERROR =
  /Failed to fetch dynamically imported module|error loading dynamically imported module|Importing a module script failed|Unable to preload CSS/i

export function isChunkLoadError(err: unknown): boolean {
  return err instanceof Error && CHUNK_ERROR.test(err.message)
}

interface ReloadWindow {
  sessionStorage: FlagStorage
  location: Pick<Location, 'reload' | 'assign'>
  addEventListener: (type: 'vite:preloadError', listener: (e: Event) => void) => void
}

export function installChunkReload(router: Router, win: ReloadWindow = window): void {
  win.addEventListener('vite:preloadError', (event) => {
    if (!claimReload(win.sessionStorage)) return
    // Keep Vite from rethrowing; the page is about to reload.
    event.preventDefault()
    win.location.reload()
  })
  router.onError((err, to) => {
    if (!isChunkLoadError(err) || !claimReload(win.sessionStorage)) return
    // Land directly on the page the user was opening.
    win.location.assign(to.fullPath)
  })
  router.isReady().then(
    () => clearReloadFlag(win.sessionStorage),
    () => {},
  )
}
