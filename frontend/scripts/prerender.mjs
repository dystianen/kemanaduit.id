// After `vite build`: renders the landing page to HTML (src/app/prerender.ts) and writes
// dist/landing.html, the client shell with the page's markup and styles already in it.
// Caddy serves it for `/` only; every other path keeps the empty shell (dist/index.html).
import { readFile, rm, writeFile } from 'node:fs/promises'
import { fileURLToPath } from 'node:url'
import { build } from 'vite'

const root = fileURLToPath(new URL('..', import.meta.url))
const dist = `${root}dist`
const ssrOut = `${root}node_modules/.tmp/prerender`
const LANDING = 'src/features/landing/pages/LandingPage.vue'

await build({
  root,
  logLevel: 'warn',
  build: { ssr: 'src/app/prerender.ts', outDir: ssrOut, emptyOutDir: true },
})
const { render } = await import(`${ssrOut}/prerender.js`)
const html = await render()

// The landing chunk's own CSS and JS (and what it imports statically), so the page is styled
// before any script runs and its chunk is fetched alongside the entry.
const manifest = JSON.parse(await readFile(`${dist}/.vite/manifest.json`, 'utf8'))
const css = new Set()
const js = new Set()
const seen = new Set()
;(function walk(key) {
  if (seen.has(key)) return
  seen.add(key)
  const chunk = manifest[key]
  if (!chunk) throw new Error(`prerender: ${key} is not in the build manifest`)
  // The entry and what it pulls in are already in the shell.
  if (chunk.isEntry) return
  js.add(chunk.file)
  for (const c of chunk.css ?? []) css.add(c)
  for (const i of chunk.imports ?? []) walk(i)
})(LANDING)

const head = [
  ...[...css].map((f) => `<link rel="stylesheet" crossorigin href="/${f}">`),
  ...[...js].map((f) => `<link rel="modulepreload" crossorigin href="/${f}">`),
].join('\n    ')

const shell = await readFile(`${dist}/index.html`, 'utf8')
if (!shell.includes('<div id="app"></div>')) throw new Error('prerender: #app not found')
const page = shell
  .replace('</head>', `    ${head}\n  </head>`)
  .replace('<div id="app"></div>', `<div id="app">${html}</div>`)
await writeFile(`${dist}/landing.html`, page)

// The manifest was only needed here; it isn't served.
await rm(`${dist}/.vite`, { recursive: true, force: true })
await rm(ssrOut, { recursive: true, force: true })
console.log(`prerender: dist/landing.html (${(page.length / 1024).toFixed(1)} kB)`)
