/*
 * Build-time render of the landing page (scripts/prerender.mjs), so crawlers and the first
 * paint get the real text instead of an empty #app. Not hydrated: main.ts mounts a normal app
 * over it, which replaces this markup with the same page once the JS has loaded.
 */
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia } from 'pinia'
import { createSSRApp } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { renderToString } from 'vue/server-renderer'
import LandingPage from '@/features/landing/pages/LandingPage.vue'
import { queryClient } from '@/shared/api/queryClient'
import { i18n } from '@/shared/i18n'

export async function render(): Promise<string> {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: LandingPage },
      { path: '/:rest(.*)*', component: LandingPage },
    ],
  })
  const app = createSSRApp(LandingPage)
  i18n.global.locale.value = 'id'
  app.use(i18n)
  app.use(createPinia())
  app.use(router)
  app.use(VueQueryPlugin, { queryClient })
  await router.push('/')
  await router.isReady()
  return renderToString(app)
}
