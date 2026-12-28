import { fileURLToPath, URL } from 'node:url'
import VueI18nPlugin from '@intlify/unplugin-vue-i18n/vite'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { VitePWA } from 'vite-plugin-pwa'
import { defineConfig } from 'vitest/config'

const BG = '#161617'
/** Served by the backend: never answered from the SPA shell or a cache. */
const BACKEND = /^\/(api|telegram|healthz)(\/|$)/
/** Backend for the dev/preview proxy; override e.g. `VITE_API_TARGET=http://127.0.0.1:8099`. */
const proxy = { '/api': process.env.VITE_API_TARGET || 'http://localhost:8080' }

export default defineConfig(({ isSsrBuild }) => ({
  plugins: [
    vue(),
    // Precompiles src/locales/*.json, so the runtime-only vue-i18n build (no compiler) is used.
    VueI18nPlugin({
      include: [fileURLToPath(new URL('./src/locales/**', import.meta.url))],
      runtimeOnly: true,
      compositionOnly: true,
      fullInstall: false,
      strictMessage: true,
    }),
    tailwindcss(),
    // The landing prerender (scripts/prerender.mjs) is an SSR build: no service worker there.
    !isSsrBuild &&
      VitePWA({
        registerType: 'prompt',
        // PwaUpdater registers through virtual:pwa-register/vue; no extra registerSW.js script.
        injectRegister: false,
        includeAssets: ['favicon.svg', 'apple-touch-icon-180x180.png'],
        manifest: {
          id: '/',
          name: 'Kemanaduit',
          short_name: 'Kemanaduit',
          description: 'Catat keuangan cukup lewat chat Telegram.',
          lang: 'id',
          start_url: '/dashboard',
          scope: '/',
          display: 'standalone',
          orientation: 'portrait',
          background_color: BG,
          theme_color: BG,
          categories: ['finance'],
          icons: [
            { src: '/pwa-192x192.png', sizes: '192x192', type: 'image/png', purpose: 'any' },
            { src: '/pwa-512x512.png', sizes: '512x512', type: 'image/png', purpose: 'any' },
            {
              src: '/maskable-icon-512x512.png',
              sizes: '512x512',
              type: 'image/png',
              purpose: 'maskable',
            },
          ],
          shortcuts: [
            {
              name: 'Catat transaksi',
              short_name: 'Catat',
              url: '/dashboard/transactions?new=1',
              icons: [{ src: '/pwa-192x192.png', sizes: '192x192', type: 'image/png' }],
            },
            {
              name: 'Summary',
              url: '/dashboard/summary',
              icons: [{ src: '/pwa-192x192.png', sizes: '192x192', type: 'image/png' }],
            },
          ],
        },
        workbox: {
          // Push notifications (daily reminder, budget alerts): public/push-sw.js.
          importScripts: ['push-sw.js'],
          globPatterns: ['**/*.{js,css,html,svg,woff2,webp,png}'],
          // Landing-page screenshots and the link-preview image: only guests and crawlers fetch them.
          globIgnores: ['landing/**', 'og-image.png'],
          navigateFallback: '/index.html',
          navigateFallbackDenylist: [BACKEND],
          cleanupOutdatedCaches: true,
          // Private, always-fresh data: straight to the network, never stored.
          runtimeCaching: [
            {
              // Serialised into sw.js, so the pattern is inlined (no closure over BACKEND).
              urlPattern: ({ url, sameOrigin }) =>
                sameOrigin && /^\/(api|telegram|healthz)(\/|$)/.test(url.pathname),
              handler: 'NetworkOnly',
            },
          ],
        },
        devOptions: { enabled: false },
      }),
  ],
  // scripts/prerender.mjs reads it to link the landing chunk's CSS, then deletes it.
  build: { manifest: !isSsrBuild },
  resolve: {
    alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) },
  },
  server: {
    host: true,
    port: 5173,
    proxy,
  },
  // `vite preview` serves the real build (with the service worker); it needs the API too.
  preview: {
    port: 4173,
    proxy,
    // Phone testing over a cloudflared tunnel (quick tunnel or kemanaduit.id, see README).
    allowedHosts: ['.trycloudflare.com', 'kemanaduit.id', '.kemanaduit.id'],
  },
  test: {
    environment: 'jsdom',
    include: ['tests/**/*.test.ts'],
    setupFiles: ['tests/setup.ts'],
    alias: {
      'virtual:pwa-register/vue': fileURLToPath(
        new URL('./tests/mocks/pwa-register-vue.ts', import.meta.url),
      ),
    },
  },
}))
