import type { Directive } from 'vue'

/*
 * `v-reveal="'tilt'"`: plays the element's entrance (styled in LandingPage.vue by
 * `[data-reveal="<kind>"]`) once, the first time it scrolls into view. Without
 * IntersectionObserver, or with reduced motion, the element is simply shown.
 */
let observer: IntersectionObserver | null = null

function shared(): IntersectionObserver | null {
  if (typeof IntersectionObserver === 'undefined') return null
  observer ??= new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue
        e.target.classList.add('is-in')
        observer?.unobserve(e.target)
      }
    },
    { rootMargin: '0px 0px -12% 0px', threshold: 0.12 },
  )
  return observer
}

export const vReveal: Directive<HTMLElement, string | undefined> = {
  mounted(el, binding) {
    el.dataset.reveal = binding.value ?? 'rise'
    const io = shared()
    if (!io || window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      el.classList.add('is-in')
      return
    }
    io.observe(el)
  },
  unmounted(el) {
    observer?.unobserve(el)
  },
}
