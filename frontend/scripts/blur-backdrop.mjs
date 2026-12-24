// Pre-blurs the dashboard backdrop photo. Glass panels then need no live backdrop-filter
// (which browsers drop while animating and which is costly on phones): the room is already
// soft, and the panels are plain translucent layers over it.
// Sources (crisp, not served) live in assets-src/bg/. Usage: npm run blur-backdrop
import sharp from 'sharp'

const jobs = [
  {
    src: 'assets-src/bg/room-1920.webp',
    out: 'public/bg/room-soft-1920.webp',
    sigma: 9,
    quality: 62,
  },
  {
    src: 'assets-src/bg/room-960.webp',
    out: 'public/bg/room-soft-960.webp',
    sigma: 5,
    quality: 60,
  },
]

for (const { src, out, sigma, quality } of jobs) {
  const info = await sharp(src).blur(sigma).webp({ quality }).toFile(out)
  console.log(`${out}: ${info.width}x${info.height}, ${Math.round(info.size / 1024)} KB`)
}
