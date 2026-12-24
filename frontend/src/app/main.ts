import '@/styles/main.css'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia } from 'pinia'
import { createApp } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import { setUnauthorizedHandler } from '@/shared/api/client'
import { queryClient } from '@/shared/api/queryClient'
import App from './App.vue'
import { createAppRouter } from './router'

const app = createApp(App)
const pinia = createPinia()
const router = createAppRouter()

app.use(pinia)
app.use(router)
app.use(VueQueryPlugin, { queryClient })

// A 401 on any request means the session is gone: forget it and go to login.
// During the initial guard check the current route is not yet a protected one,
// so the guard itself performs that redirect.
setUnauthorizedHandler(() => {
  useSessionStore(pinia).clear()
  const current = router.currentRoute.value
  if (current.matched.some((r) => r.meta.requiresAuth)) {
    void router.replace({ name: 'login', query: { redirect: current.fullPath } })
  }
})

app.mount('#app')
