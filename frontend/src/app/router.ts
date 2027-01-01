import {
  createRouter,
  createWebHistory,
  type RouteRecordRaw,
  type Router,
  type RouterHistory,
} from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import { guides } from '@/features/guides/content'
import { t } from '@/shared/i18n'
import { useToast } from '@/shared/ui/useToast'

declare module 'vue-router' {
  interface RouteMeta {
    /** i18n key of the page title shown in the TopBar and document title. */
    titleKey?: string
    /** i18n key of a complete document title, without the " · kemanaduit.id" suffix (landing). */
    fullTitleKey?: string
    /** A complete document title as plain text (the Indonesian-only guide pages). */
    documentTitle?: string
    requiresAuth?: boolean
    /** Logged-in users are sent on to the dashboard. */
    guestOnly?: boolean
  }
}

export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    name: 'landing',
    component: () => import('@/features/landing/pages/LandingPage.vue'),
    meta: { guestOnly: true, fullTitleKey: 'landing.seoTitle' },
  },
  // Public pages for search engines; open to everyone, logged in or not.
  ...guides.map((g): RouteRecordRaw => ({
    path: g.path,
    name: `guide:${g.path.slice(1)}`,
    component: () => import('@/features/guides/pages/GuidePage.vue'),
    meta: { documentTitle: g.title },
  })),
  {
    path: '/login',
    name: 'login',
    component: () => import('@/features/auth/pages/LoginPage.vue'),
    meta: { titleKey: 'nav.login', guestOnly: true },
  },
  {
    path: '/auth/magic',
    name: 'magic',
    component: () => import('@/features/auth/pages/MagicPage.vue'),
    meta: { titleKey: 'nav.login' },
  },
  {
    path: '/undangan/:token',
    name: 'invite',
    component: () => import('@/features/groups/pages/InvitePage.vue'),
    meta: { titleKey: 'nav.invite' },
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
        meta: { titleKey: 'nav.overview' },
      },
      {
        path: 'transactions',
        name: 'transactions',
        component: () => import('@/features/transactions/pages/TransactionsPage.vue'),
        meta: { titleKey: 'nav.transactions' },
      },
      {
        path: 'wallets',
        name: 'wallets',
        component: () => import('@/features/wallets/pages/WalletsPage.vue'),
        meta: { titleKey: 'nav.wallets' },
      },
      {
        path: 'categories',
        name: 'categories',
        component: () => import('@/features/categories/pages/CategoriesPage.vue'),
        meta: { titleKey: 'nav.categories' },
      },
      {
        path: 'summary',
        name: 'summary',
        component: () => import('@/features/reports/pages/SummaryPage.vue'),
        meta: { titleKey: 'nav.summary' },
      },
      {
        path: 'goals',
        name: 'goals',
        component: () => import('@/features/goals/pages/GoalsPage.vue'),
        meta: { titleKey: 'nav.goals' },
      },
      {
        path: 'recurring',
        name: 'recurring',
        component: () => import('@/features/recurring/pages/RecurringPage.vue'),
        meta: { titleKey: 'nav.recurring' },
      },
      {
        path: 'debts',
        name: 'debts',
        component: () => import('@/features/debts/pages/DebtsPage.vue'),
        meta: { titleKey: 'nav.debts' },
      },
      {
        path: 'groups',
        name: 'groups',
        component: () => import('@/features/groups/pages/GroupsPage.vue'),
        meta: { titleKey: 'nav.groups' },
      },
      {
        path: 'setup',
        name: 'setup',
        component: () => import('@/features/onboarding/pages/SetupPage.vue'),
        meta: { titleKey: 'nav.setup' },
      },
      {
        path: 'settings',
        name: 'settings',
        component: () => import('@/features/settings/pages/SettingsPage.vue'),
        meta: { titleKey: 'nav.settings' },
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

/** New accounts land on the setup guide once per page load; after that they may roam freely. */
let setupOffered = false
export function resetSetupOffer() {
  setupOffered = false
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
        if (needsAuth) useToast().error(session.loadError ?? t('errors.cannotConnect'))
        return true
      }
    }

    if (needsAuth && !session.me) return { name: 'login', query: { redirect: to.fullPath } }
    if (to.name === 'setup') setupOffered = true
    if (needsAuth && session.me?.onboarded === false && !setupOffered) {
      setupOffered = true
      return { name: 'setup' }
    }
    if (to.meta.guestOnly && session.me) return safeRedirect(to.query.redirect)
    return true
  })

  return router
}
