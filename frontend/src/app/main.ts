import '@/styles/main.css'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia } from 'pinia'
import { createApp } from 'vue'
import { queryClient } from '@/shared/api/queryClient'
import { captureInstallPrompt } from '@/shared/lib/useInstallPrompt'
import App from './App.vue'
import { installChunkReload } from './chunkReload'
import { createAppRouter } from './router'
import { installUnauthorizedHandler } from './unauthorized'

// Before anything else: Chrome fires beforeinstallprompt once, early.
captureInstallPrompt()

const app = createApp(App)
const pinia = createPinia()
const router = createAppRouter()

app.use(pinia)
app.use(router)
app.use(VueQueryPlugin, { queryClient })

installUnauthorizedHandler(router, pinia)
installChunkReload(router)

app.mount('#app')
