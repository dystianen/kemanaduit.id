// After `vite build`: renders the public pages (src/app/prerender.ts) into copies of the client
// shell with each page's markup, styles, title, meta tags and structured data already in them:
//   /                    → dist/landing.html
//   /catat-keuangan-…    → dist/catat-keuangan-….html
// Caddy serves those for their paths; every other path keeps the empty shell (dist/index.html).
// Also writes dist/sitemap.xml listing the same pages.
import { readFile, rm, writeFile } from 'node:fs/promises'
import { fileURLToPath } from 'node:url'
import { build } from 'vite'

const SITE = 'https://kemanaduit.id'
const root = fileURLToPath(new URL('..', import.meta.url))
const dist = `${root}dist`
const ssrOut = `${root}node_modules/.tmp/prerender`

await build({
  root,
  logLevel: 'warn',
  build: { ssr: 'src/app/prerender.ts', outDir: ssrOut, emptyOutDir: true },
})
const { renderAll } = await import(`${ssrOut}/prerender.js`)
const pages = await renderAll()

const manifest = JSON.parse(await readFile(`${dist}/.vite/manifest.json`, 'utf8'))
/** A page chunk's own CSS and JS (and what it imports statically), so the page is styled
 *  before any script runs and its chunk is fetched alongside the entry. */
function assets(source) {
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
  })(source)
  return [
    ...[...css].map((f) => `<link rel="stylesheet" crossorigin href="/${f}">`),
    ...[...js].map((f) => `<link rel="modulepreload" crossorigin href="/${f}">`),
  ]
}

const attr = (s) =>
  s
    .replaceAll('&', '&amp;')
    .replaceAll('"', '&quot;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
const text = (s) => s.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')

/** Replaces exactly one match, so a changed index.html fails the build instead of shipping
 *  pages with the landing page's meta tags. */
function replaceOne(html, re, value, what) {
  let n = 0
  const out = html.replace(re, (_m, open, close) => {
    n++
    return `${open}${value}${close}`
  })
  if (n !== 1) throw new Error(`prerender: expected one ${what} in index.html, found ${n}`)
  return out
}
const metaRe = (key, name) => new RegExp(`(<meta\\s+${key}="${name}"\\s+content=")[^"]*(")`, 'g')

const shell = await readFile(`${dist}/index.html`, 'utf8')
if (!shell.includes('<div id="app"></div>')) throw new Error('prerender: #app not found')

for (const p of pages) {
  const url = `${SITE}${p.path}`
  let html = shell
  html = replaceOne(html, /(<title>)[^<]*(<\/title>)/g, text(p.title), '<title>')
  html = replaceOne(html, /(<link rel="canonical" href=")[^"]*(")/g, attr(url), 'canonical')
  html = replaceOne(html, metaRe('property', 'og:url'), attr(url), 'og:url')
  html = replaceOne(html, metaRe('property', 'og:title'), attr(p.title), 'og:title')
  html = replaceOne(html, metaRe('name', 'twitter:title'), attr(p.title), 'twitter:title')
  if (p.description) {
    const d = attr(p.description)
    html = replaceOne(html, metaRe('name', 'description'), d, 'description')
    html = replaceOne(html, metaRe('property', 'og:description'), d, 'og:description')
    html = replaceOne(html, metaRe('name', 'twitter:description'), d, 'twitter:description')
  }
  const jsonLd = JSON.stringify(p.jsonLd).replaceAll('<', '\\u003c')
  const head = [...assets(p.source), `<script type="application/ld+json">${jsonLd}</script>`]
  html = html
    // Functions, so a `$` in the page text is not read as a replacement pattern.
    .replace('</head>', () => `    ${head.join('\n    ')}\n  </head>`)
    .replace('<div id="app"></div>', () => `<div id="app">${p.html}</div>`)
  const file = p.path === '/' ? 'landing.html' : `${p.path.slice(1)}.html`
  await writeFile(`${dist}/${file}`, html)
  console.log(`prerender: dist/${file} (${(html.length / 1024).toFixed(1)} kB)`)
}

const today = new Date().toISOString().slice(0, 10)
const sitemap = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${pages.map((p) => `  <url>\n    <loc>${SITE}${p.path}</loc>\n    <lastmod>${today}</lastmod>\n  </url>`).join('\n')}
</urlset>
`
await writeFile(`${dist}/sitemap.xml`, sitemap)

// The manifest was only needed here; it isn't served.
await rm(`${dist}/.vite`, { recursive: true, force: true })
await rm(ssrOut, { recursive: true, force: true })
console.log(`prerender: dist/sitemap.xml (${pages.length} pages)`)
