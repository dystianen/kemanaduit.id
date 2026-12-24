<template>
  <div class="pointer-events-none fixed inset-0 -z-10 overflow-hidden bg-bg" aria-hidden="true">
    <div class="glow glow-orange" />
    <div class="glow glow-plum" />
    <div class="glow glow-amber" />
  </div>
</template>

<style scoped>
.glow {
  position: absolute;
  border-radius: 9999px;
  filter: blur(48px);
  transform: translateZ(0);
}
.glow-orange {
  top: -18vmax;
  right: -14vmax;
  width: 62vmax;
  height: 62vmax;
  opacity: 0.35;
  background: radial-gradient(circle, var(--color-glow-orange) 0%, transparent 68%);
}
.glow-plum {
  top: 28%;
  left: -24vmax;
  width: 64vmax;
  height: 64vmax;
  opacity: 0.35;
  background: radial-gradient(circle, var(--color-glow-plum) 0%, transparent 70%);
}
.glow-amber {
  bottom: -30vmax;
  left: 50%;
  width: 70vmax;
  height: 50vmax;
  margin-left: -35vmax;
  opacity: 0.15;
  background: radial-gradient(ellipse, var(--color-glow-amber) 0%, transparent 70%);
}
</style>
