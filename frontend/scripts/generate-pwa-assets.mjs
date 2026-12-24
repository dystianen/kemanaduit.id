// Renders the PWA icons in public/ from the SVG sources. Run: npm run generate-pwa-assets
import { fileURLToPath } from 'node:url'
import sharp from 'sharp'

const pub = (f) => fileURLToPath(new URL(`../public/${f}`, import.meta.url))
const BG = '#161617'

const jobs = [
  // Rounded tile on transparency ("any" purpose).
  { src: 'pwa-icon.svg', out: 'pwa-192x192.png', size: 192 },
  { src: 'pwa-icon.svg', out: 'pwa-512x512.png', size: 512 },
  // Full-bleed, star inside the 80 % safe zone.
  { src: 'pwa-maskable.svg', out: 'maskable-icon-512x512.png', size: 512 },
  // iOS rounds the corners itself and shows transparency as black: flatten onto the bg.
  { src: 'pwa-icon.svg', out: 'apple-touch-icon-180x180.png', size: 180, flatten: true },
]

for (const { src, out, size, flatten } of jobs) {
  let img = sharp(pub(src), { density: Math.ceil((72 * size) / 32) }).resize(size, size)
  if (flatten) img = img.flatten({ background: BG })
  await img.png({ compressionLevel: 9 }).toFile(pub(out))
  console.log(`public/${out} (${size}x${size})`)
}
