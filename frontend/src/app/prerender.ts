/*
 * Build-time render of the public pages (scripts/prerender.mjs): the landing page and the
 * guides, so crawlers and the first paint get the real text instead of an empty #app. Not
 * hydrated: main.ts mounts a normal app over it, which replaces this markup with the same
 * page once the JS has loaded.
 */
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia } from 'pinia'
import { createSSRApp, type Component } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { renderToString } from 'vue/server-renderer'
import { guides, SITE_URL, type Guide } from '@/features/guides/content'
import GuidePage from '@/features/guides/pages/GuidePage.vue'
import LandingPage from '@/features/landing/pages/LandingPage.vue'
import { queryClient } from '@/shared/api/queryClient'
import { i18n } from '@/shared/i18n'

export interface PrerenderedPage {
  path: string
  /** Source file of the page component: its key in the client build manifest. */
  source: string
  html: string
  title: string
  description: string
  /** Extra structured data for this page (the site-wide graph is in index.html). */
  jsonLd: object
}

const LANDING_SOURCE = 'src/features/landing/pages/LandingPage.vue'
const GUIDE_SOURCE = 'src/features/guides/pages/GuidePage.vue'
const LANDING_FAQ = ['q1', 'q2', 'q3', 'q4', 'q5', 'q6']

async function renderPage(path: string, page: Component): Promise<string> {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:rest(.*)*', component: page }],
  })
  const app = createSSRApp(page)
  app.use(i18n)
  app.use(createPinia())
  app.use(router)
  app.use(VueQueryPlugin, { queryClient })
  await router.push(path)
  await router.isReady()
  return renderToString(app)
}

function faqPage(items: { q: string; a: string }[]) {
  return {
    '@type': 'FAQPage',
    mainEntity: items.map((f) => ({
      '@type': 'Question',
      name: f.q,
      acceptedAnswer: { '@type': 'Answer', text: f.a },
    })),
  }
}

function guideJsonLd(g: Guide) {
  const url = `${SITE_URL}${g.path}`
  return {
    '@context': 'https://schema.org',
    '@graph': [
      {
        '@type': g.kind === 'article' ? 'Article' : 'WebPage',
        '@id': `${url}#page`,
        url,
        name: g.title,
        headline: g.h1,
        description: g.description,
        inLanguage: 'id-ID',
        isPartOf: { '@id': `${SITE_URL}/#website` },
        publisher: { '@id': `${SITE_URL}/#org` },
        ...(g.kind === 'article' ? { author: { '@id': `${SITE_URL}/#org` } } : {}),
        breadcrumb: { '@id': `${url}#breadcrumb` },
      },
      {
        '@type': 'BreadcrumbList',
        '@id': `${url}#breadcrumb`,
        itemListElement: [
          { '@type': 'ListItem', position: 1, name: 'Kemanaduit', item: `${SITE_URL}/` },
          { '@type': 'ListItem', position: 2, name: g.linkLabel, item: url },
        ],
      },
      faqPage(g.faq),
    ],
  }
}

export async function renderAll(): Promise<PrerenderedPage[]> {
  i18n.global.locale.value = 'id'
  const t = i18n.global.t
  const pages: PrerenderedPage[] = [
    {
      path: '/',
      source: LANDING_SOURCE,
      html: await renderPage('/', LandingPage),
      title: t('landing.seoTitle'),
      description: '',
      jsonLd: {
        '@context': 'https://schema.org',
        ...faqPage(
          LANDING_FAQ.map((k) => ({ q: t(`landing.faq.${k}.q`), a: t(`landing.faq.${k}.a`) })),
        ),
      },
    },
  ]
  for (const g of guides) {
    pages.push({
      path: g.path,
      source: GUIDE_SOURCE,
      html: await renderPage(g.path, GuidePage),
      title: g.title,
      description: g.description,
      jsonLd: guideJsonLd(g),
    })
  }
  return pages
}
