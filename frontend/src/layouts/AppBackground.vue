<template>
  <div class="pointer-events-none fixed inset-0 -z-10 overflow-hidden bg-bg" aria-hidden="true">
    <div class="stars" />
    <div class="aurora aurora-1" />
    <div class="aurora aurora-2" />
    <div class="aurora aurora-3" />
    <div class="horizon" />
  </div>
</template>

<style scoped>
/*
 * Polar night: a faint star field under three soft aurora blobs. The blobs are plain radial
 * gradients (already soft, so no blur filter) and drift on a slow transform-only loop. This is
 * the app's only ambient motion; it stops under prefers-reduced-motion.
 */
.stars {
  position: absolute;
  inset: 0;
  opacity: 0.55;
  background-image: var(--image-starfield), var(--image-starfield);
  background-size:
    640px 640px,
    440px 440px;
  background-position:
    0 0,
    213px 157px;
}

.aurora {
  position: absolute;
  border-radius: 9999px;
  will-change: transform;
  animation: drift 52s var(--ease-out) infinite alternate;
}

/* Teal/green curtain, upper-left to top. */
.aurora-1 {
  top: -26vmax;
  left: -12vmax;
  width: 92vmax;
  height: 48vmax;
  opacity: 0.22;
  background: radial-gradient(
    closest-side,
    var(--color-aurora-1),
    color-mix(in srgb, var(--color-aurora-1) 40%, transparent) 45%,
    transparent
  );
  --drift-x: 6vmax;
  --drift-y: 3vmax;
  rotate: -14deg;
  animation-duration: 46s;
}

/* Indigo body of the sky, centre-right. */
.aurora-2 {
  top: 14%;
  right: -26vmax;
  width: 78vmax;
  height: 78vmax;
  opacity: 0.45;
  background: radial-gradient(
    closest-side,
    var(--color-aurora-2),
    color-mix(in srgb, var(--color-aurora-2) 45%, transparent) 55%,
    transparent
  );
  --drift-x: -5vmax;
  --drift-y: 4vmax;
  animation-duration: 58s;
  animation-delay: -12s;
}

/* Violet glow along the bottom. */
.aurora-3 {
  bottom: -34vmax;
  left: 50%;
  width: 96vmax;
  height: 56vmax;
  margin-left: -48vmax;
  opacity: 0.18;
  background: radial-gradient(
    closest-side,
    var(--color-aurora-3),
    color-mix(in srgb, var(--color-aurora-3) 40%, transparent) 50%,
    transparent
  );
  --drift-x: 4vmax;
  --drift-y: -3vmax;
  animation-duration: 50s;
  animation-delay: -24s;
}

/* Keeps the lower half dark so text stays crisp over the aurora. */
.horizon {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    transparent 0%,
    color-mix(in srgb, var(--color-bg) 35%, transparent) 70%
  );
}

@keyframes drift {
  from {
    transform: translate3d(0, 0, 0) scale(1);
  }
  to {
    transform: translate3d(var(--drift-x, 0), var(--drift-y, 0), 0) scale(1.08);
  }
}

@media (prefers-reduced-motion: reduce) {
  .aurora {
    animation: none;
    will-change: auto;
  }
}
</style>
