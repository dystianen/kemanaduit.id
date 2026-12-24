<script setup lang="ts">
import { onMounted, ref } from 'vue'

/*
 * Room backdrop: a dark interior photo behind the glass panels (photo by Levente Gyulai on
 * Unsplash, Unsplash License), pre-blurred at build time (scripts/blur-backdrop.mjs) so the
 * glass panels need no live backdrop-filter. The page paints first on the plain graphite background; the
 * photo is fetched afterwards (960 px on small screens, 1920 px otherwise) and fades in once
 * decoded, so it never delays first paint or the entry bundle.
 */
const src = ref<string | null>(null)

onMounted(() => {
  const url = window.matchMedia('(max-width: 900px)').matches
    ? '/bg/room-soft-960.webp'
    : '/bg/room-soft-1920.webp'
  const img = new Image()
  img.decoding = 'async'
  img.onload = () => {
    src.value = url
  }
  img.src = url
})
</script>

<template>
  <div
    class="backdrop pointer-events-none fixed inset-x-0 top-0 -z-10 overflow-hidden bg-bg"
    aria-hidden="true"
  >
    <div
      class="photo"
      :class="{ 'photo-ready': src }"
      :style="src ? { backgroundImage: `url(${src})` } : undefined"
    />
    <div class="shade" />
    <div class="vignette" />
  </div>
</template>

<style scoped>
/*
 * Sized to the *large* viewport, not the visible one: mobile browsers resize the visible
 * viewport while the address bar slides in and out on scroll, and an `inset: 0` layer would
 * re-scale the cover photo on every scroll, so it looked like the background moved.
 */
.backdrop {
  height: 100vh;
  height: 100lvh;
}

.photo {
  position: absolute;
  inset: -2%;
  background-position: center 40%;
  background-size: cover;
  filter: brightness(0.62) saturate(0.85);
  opacity: 0;
  transition: opacity 900ms var(--ease-out);
  will-change: transform;
  animation: settle 60s var(--ease-out) infinite alternate;
}

.photo-ready {
  opacity: 1;
}

/* Graphite wash: keeps text on glass readable over the brighter parts of the photo. */
.shade {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    color-mix(in srgb, var(--color-bg) 55%, transparent) 0%,
    color-mix(in srgb, var(--color-bg) 35%, transparent) 45%,
    color-mix(in srgb, var(--color-bg) 70%, transparent) 100%
  );
}

/* Darkens the edges so the panels read as lit from the centre. */
.vignette {
  position: absolute;
  inset: 0;
  background: radial-gradient(
    ellipse 120% 100% at 50% 40%,
    transparent 50%,
    color-mix(in srgb, var(--color-black) 45%, transparent) 100%
  );
}

/* The app's only ambient motion: a very slow push-in on the photo. */
@keyframes settle {
  from {
    transform: scale(1);
  }
  to {
    transform: scale(1.04);
  }
}

/* No ambient push-in on phones: it reads as the page moving while scrolling. */
@media (max-width: 900px), (pointer: coarse) {
  .photo {
    animation: none;
    will-change: auto;
  }
}

@media (prefers-reduced-motion: reduce) {
  .photo {
    animation: none;
    transition: none;
    will-change: auto;
  }
}
</style>
