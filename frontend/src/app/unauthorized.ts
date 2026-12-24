import type { Pinia } from 'pinia'
import type { Router } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import { setUnauthorizedHandler } from '@/shared/api/client'

/**
 * A 401 on any request means the session is gone: forget it, and if the user is on a
 * protected page send them to login (coming back afterwards). During the very first
 * navigation the current route is not yet protected, so the router guard redirects instead.
 */
export function installUnauthorizedHandler(router: Router, pinia: Pinia): void {
  setUnauthorizedHandler(() => {
    useSessionStore(pinia).clear()
    const current = router.currentRoute.value
    if (current.matched.some((r) => r.meta.requiresAuth)) {
      void router.replace({ name: 'login', query: { redirect: current.fullPath } })
    }
  })
}
