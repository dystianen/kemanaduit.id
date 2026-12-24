<template>
  <div class="pointer-events-none fixed inset-0 -z-10 overflow-hidden bg-bg" aria-hidden="true">
    <div class="blob blob-warm" />
    <div class="blob blob-neutral" />
    <div class="vignette" />
  </div>
</template>

<style scoped>
/*
 * Charcoal room light: two very soft, low-saturation light blobs (a warm grey from the top
 * centre, a neutral white from the bottom right) under a faint vignette. The blobs are plain
 * radial gradients (already soft, so no blur filter) and drift on a slow transform-only loop.
 * This is the app's only ambient motion; it stops under prefers-reduced-motion.
 */
.blob {
  position: absolute;
  border-radius: 9999px;
  will-change: transform;
  animation: drift 52s var(--ease-out) infinite alternate;
}

.blob-warm {
  top: -30vmax;
  left: 50%;
  width: 110vmax;
  height: 70vmax;
  margin-left: -55vmax;
  background: radial-gradient(
    closest-side,
    var(--color-ambient-warm),
    color-mix(in srgb, var(--color-ambient-warm) 45%, transparent) 55%,
    transparent
  );
  --drift-x: 4vmax;
  --drift-y: 3vmax;
  animation-duration: 54s;
}

.blob-neutral {
  right: -28vmax;
  bottom: -30vmax;
  width: 80vmax;
  height: 80vmax;
  background: radial-gradient(
    closest-side,
    var(--color-ambient-neutral),
    color-mix(in srgb, var(--color-ambient-neutral) 40%, transparent) 55%,
    transparent
  );
  --drift-x: -5vmax;
  --drift-y: -3vmax;
  animation-duration: 60s;
  animation-delay: -18s;
}

/* Faint vignette: darkens the edges so the panels read as lit from the centre. */
.vignette {
  position: absolute;
  inset: 0;
  background: radial-gradient(
    ellipse 120% 100% at 50% 40%,
    transparent 55%,
    color-mix(in srgb, var(--color-black) 35%, transparent) 100%
  );
}

@keyframes drift {
  from {
    transform: translate3d(0, 0, 0) scale(1);
  }
  to {
    transform: translate3d(var(--drift-x, 0), var(--drift-y, 0), 0) scale(1.06);
  }
}

@media (prefers-reduced-motion: reduce) {
  .blob {
    animation: none;
    will-change: auto;
  }
}
</style>
