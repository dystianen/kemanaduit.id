import { onBeforeUnmount, onMounted } from 'vue'

/** Ignore blips shorter than this (e.g. a system dialog flashing over the page). */
export const RETURN_MIN_HIDDEN_MS = 1_000

/**
 * Calls `onReturn` whenever the app becomes visible again after being hidden, e.g. the user
 * switches to Telegram to record a transaction and comes back to the PWA or tab. Data is
 * normally treated as fresh for 30 s, which is exactly the window in which people come back,
 * so refetching on focus alone wasn't enough.
 */
export function useRefreshOnReturn(onReturn: () => void, now: () => number = Date.now) {
  let hiddenAt: number | null = null

  function onVisibility() {
    if (document.visibilityState === 'hidden') {
      hiddenAt = now()
      return
    }
    if (hiddenAt !== null && now() - hiddenAt >= RETURN_MIN_HIDDEN_MS) onReturn()
    hiddenAt = null
  }

  /** Restored from the back/forward cache: the page may be arbitrarily old. */
  function onPageShow(e: PageTransitionEvent) {
    if (e.persisted) onReturn()
  }

  onMounted(() => {
    document.addEventListener('visibilitychange', onVisibility)
    window.addEventListener('pageshow', onPageShow)
  })
  onBeforeUnmount(() => {
    document.removeEventListener('visibilitychange', onVisibility)
    window.removeEventListener('pageshow', onPageShow)
  })
}
