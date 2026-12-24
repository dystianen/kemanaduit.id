// Stand-in for vite-plugin-pwa's virtual module in vitest (aliased in vite.config.ts).
import { ref } from 'vue'

export function useRegisterSW() {
  return {
    needRefresh: ref(false),
    offlineReady: ref(false),
    updateServiceWorker: async () => {},
  }
}
