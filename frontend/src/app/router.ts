import {
  createRouter,
  createWebHistory,
  type RouteRecordRaw,
  type Router,
  type RouterHistory,
} from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import { useToast } from '@/shared/ui/useToast'

declare module 'vue-router' {
  interface RouteMeta {
    /** Page title shown in the TopBar and document title. */
    title?: string
    requiresAuth?: boolean
    /** Logged-in users are sent on to the dashboard. */
    guestOnly?: boolean
  }
}

export const routes: RouteRecordRaw[] = [
  { path: '/', redirect: '/dashboard' },
  {
    path: '/login',
    name: 'login',
    component: () => import('@/features/auth/pages/LoginPage.vue'),
    meta: { title: 'Masuk', guestOnly: true },
  },
  {
    path: '/auth/magic',
    name: 'magic',
    component: () => import('@/features/auth/pages/MagicPage.vue'),
    meta: { title: 'Masuk' },
  },
  {
    path: '/undangan/:token',
    name: 'invite',
    component: () => import('@/features/groups/pages/InvitePage.vue'),
    meta: { title: 'Undangan Grup' },
  },
  {
    path: '/dashboard',
    component: () => import('@/layouts/DashboardLayout.vue'),
    meta: { requiresAuth: true },
    children: [
      {
        path: '',
        name: 'overview',
        component: () => import('@/features/reports/pages/OverviewPage.vue'),
        meta: { title: 'Overview' },
      },
      {
        path: 'transactions',
        name: 'transactions',
        component: () => import('@/features/transactions/pages/TransactionsPage.vue'),
        meta: { title: 'Transaksi' },
      },
      {
        path: 'wallets',
        name: 'wallets',
        component: () => import('@/features/wallets/pages/WalletsPage.vue'),
        meta: { title: 'Kantong' },
      },
      {
        path: 'categories',
        name: 'categories',
        component: () => import('@/features/categories/pages/CategoriesPage.vue'),
        meta: { title: 'Kategori' },
      },
      {
        path: 'summary',
        name: 'summary',
        component: () => import('@/features/reports/pages/SummaryPage.vue'),
        meta: { title: 'Summary' },
      },
      {
        path: 'groups',
        name: 'groups',
        component: () => import('@/features/groups/pages/GroupsPage.vue'),
        meta: { title: 'Grup' },
      },
      {
        path: 'settings',
        name: 'settings',
        component: () => import('@/features/settings/pages/SettingsPage.vue'),
        meta: { title: 'Pengaturan' },
      },
    ],
  },
  { path: '/:pathMatch(.*)*', redirect: '/dashboard' },
]

/** Only same-app absolute paths are accepted as a post-login redirect target. */
export function safeRedirect(value: unknown): string {
  return typeof value === 'string' && value.startsWith('/') && !value.startsWith('//')
    ? value
    : '/dashboard'
}

export function createAppRouter(history: RouterHistory = createWebHistory()): Router {
  const router = createRouter({
    history,
    routes,
    scrollBehavior: (_to, _from, saved) => saved ?? { top: 0 },
  })

  // Dashboard pages scroll inside #app-scroll (see DashboardLayout), which scrollBehavior
  // does not reach: reset it on real navigations, but not on query-only changes (filters).
  router.afterEach((to, from) => {
    if (to.path === from.path) return
    document.getElementById('app-scroll')?.scrollTo({ top: 0 })
  })

  router.beforeEach(async (to) => {
    const session = useSessionStore()
    const needsAuth = to.matched.some((r) => r.meta.requiresAuth)
    if (!needsAuth && !to.meta.guestOnly) return true

    if (!session.me) {
      try {
        await session.load()
      } catch {
        // Network/5xx: stay on the route; DashboardLayout shows a retry state.
        if (needsAuth) useToast().error(session.loadError ?? 'Tidak dapat terhubung ke server.')
        return true
      }
    }

    if (needsAuth && !session.me) return { name: 'login', query: { redirect: to.fullPath } }
    if (to.meta.guestOnly && session.me) return safeRedirect(to.query.redirect)
    return true
  })

  router.afterEach((to) => {
    document.title = to.meta.title ? `${to.meta.title} · Northstar` : 'Northstar'
  })

  return router
}
