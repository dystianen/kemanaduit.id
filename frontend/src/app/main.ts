import '@/styles/main.css'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia } from 'pinia'
import { createApp } from 'vue'
import { queryClient } from '@/shared/api/queryClient'
import { i18n, initLocale } from '@/shared/i18n'
import { captureInstallPrompt } from '@/shared/lib/useInstallPrompt'
import App from './App.vue'
import { installChunkReload } from './chunkReload'
import { createAppRouter } from './router'
import { installUnauthorizedHandler } from './unauthorized'

// Before anything else: Chrome fires beforeinstallprompt once, early.
captureInstallPrompt()
// Logged-out language until /me answers with the account's own.
initLocale()

const app = createApp(App)
const pinia = createPinia()
const router = createAppRouter()

app.use(i18n)
app.use(pinia)
app.use(router)
app.use(VueQueryPlugin, { queryClient })

installUnauthorizedHandler(router, pinia)
installChunkReload(router)

// After the first route (and its lazy page) is ready: on `/` the prerendered landing page
// stays on screen until the live one replaces it, with no blank frame in between.
// A failed first navigation (chunkReload handles it) still mounts the app.
void router
  .isReady()
  .catch(() => {})
  .then(() => app.mount('#app'))
