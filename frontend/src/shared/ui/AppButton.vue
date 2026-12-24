<script setup lang="ts">
import { LoaderCircle } from 'lucide-vue-next'
import { computed } from 'vue'
import { RouterLink, type RouteLocationRaw } from 'vue-router'

const props = withDefaults(
  defineProps<{
    variant?: 'primary' | 'accent' | 'ghost' | 'danger' | 'ink'
    size?: 'sm' | 'md' | 'lg'
    type?: 'button' | 'submit' | 'reset'
    loading?: boolean
    disabled?: boolean
    block?: boolean
    /** External link: renders `<a target="_blank">`. */
    href?: string
    /** Internal link: renders `<RouterLink>`. */
    to?: RouteLocationRaw
  }>(),
  {
    variant: 'primary',
    size: 'md',
    type: 'button',
    loading: false,
    disabled: false,
    block: false,
    href: undefined,
    to: undefined,
  },
)

const variants = {
  /** Solid white pill, dark text, no glow. */
  primary: 'bg-fg text-on-accent hover:brightness-95',
  /** Solid lime pill (FAB, "Tambah …"): the lime glow appears on hover only. */
  accent: 'bg-accent text-on-accent hover:shadow-accent hover:brightness-105',
  ghost: 'glass text-fg hover:border-fg/20 hover:bg-glass-strong',
  danger: 'bg-expense text-on-accent hover:brightness-105',
  /** Dark pill for use on a solid lime / cyan surface. */
  ink: 'bg-on-accent text-fg hover:brightness-150',
}
// All sizes keep a ≥44 px touch target.
const sizes = {
  sm: 'h-11 gap-1.5 px-4 text-sm',
  md: 'h-12 gap-2 px-5 text-[15px]',
  lg: 'h-14 gap-2.5 px-7 text-base',
}

const inactive = computed(() => props.disabled || props.loading)
const tag = computed(() =>
  props.to ? (inactive.value ? 'a' : RouterLink) : props.href ? 'a' : 'button',
)
const attrs = computed(() => {
  // Disabled links render as a plain, unfocusable <a> without href/to.
  if ((props.to || props.href) && inactive.value)
    return { role: 'link', 'aria-disabled': true, tabindex: -1 }
  if (props.to) return { to: props.to }
  if (props.href) return { href: props.href, target: '_blank', rel: 'noopener noreferrer' }
  return { type: props.type, disabled: inactive.value }
})
</script>

<template>
  <component
    :is="tag"
    v-bind="attrs"
    :aria-busy="loading || undefined"
    :class="[
      'inline-flex shrink-0 items-center justify-center rounded-full font-semibold whitespace-nowrap transition-[background-color,border-color,box-shadow,filter,scale,opacity] duration-(--duration-fast) ease-out select-none active:scale-[0.97]',
      variants[variant],
      sizes[size],
      block && 'w-full',
      inactive && 'pointer-events-none opacity-60',
    ]"
  >
    <LoaderCircle
      v-if="loading"
      class="animate-spin"
      :size="18"
      :stroke-width="2"
      aria-hidden="true"
    />
    <slot />
  </component>
</template>
