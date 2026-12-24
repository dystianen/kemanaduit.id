<script setup lang="ts">
import { LogOut } from 'lucide-vue-next'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import AppLogo from '@/shared/ui/AppLogo.vue'
import { mainNav, settingsNav } from './nav'

defineEmits<{ logout: [] }>()
const route = useRoute()

const rail = ref<HTMLElement | null>(null)
/** Position of the single active pill; null hides it (no active rail item). */
const pill = ref<{ x: number; y: number } | null>(null)
/** The pill only animates after its first placement, so it never slides in from the top. */
const ready = ref(false)

function place() {
  const el = rail.value?.querySelector<HTMLElement>('[data-rail-item][aria-current="page"]')
  pill.value = el ? { x: el.offsetLeft, y: el.offsetTop } : null
}

let observer: ResizeObserver | null = null
onMounted(() => {
  place()
  requestAnimationFrame(() => (ready.value = true))
  // The settings item sits at the bottom, so its offset follows the rail height.
  if (typeof ResizeObserver === 'function' && rail.value) {
    observer = new ResizeObserver(place)
    observer.observe(rail.value)
  }
})
onBeforeUnmount(() => observer?.disconnect())
watch(
  () => route.name,
  () => nextTick(place),
)

const itemClass = (name: string) => [
  'rail-item group relative z-[1] grid size-12 place-items-center rounded-inner transition-colors',
  route.name === name ? 'text-fg' : 'text-fg-muted hover:bg-glass hover:text-fg',
]
</script>

<template>
  <nav
    ref="rail"
    class="glass fixed top-4 bottom-4 left-4 z-30 hidden w-[72px] flex-col items-center rounded-card py-4 md:flex"
    aria-label="Navigasi utama"
  >
    <span
      :class="['rail-pill', ready && 'is-ready', !pill && 'opacity-0']"
      :style="pill ? { transform: `translate3d(${pill.x}px, ${pill.y}px, 0)` } : undefined"
      aria-hidden="true"
    >
      <svg class="rail-star" viewBox="0 0 24 24" width="8" height="8">
        <path
          d="M12 0c.6 7.4 4.6 11.4 12 12-7.4.6-11.4 4.6-12 12-.6-7.4-4.6-11.4-12-12 7.4-.6 11.4-4.6 12-12Z"
          fill="currentColor"
        />
      </svg>
    </span>

    <RouterLink
      :to="{ name: 'overview' }"
      class="mb-6 rounded-[30%]"
      aria-label="Northstar — Overview"
    >
      <AppLogo :size="44" />
    </RouterLink>

    <ul class="flex flex-1 flex-col items-center gap-2">
      <li v-for="item in mainNav" :key="item.name">
        <RouterLink
          :to="{ name: item.name }"
          :aria-label="item.label"
          :aria-current="route.name === item.name ? 'page' : undefined"
          data-rail-item
          :class="itemClass(item.name)"
        >
          <component :is="item.icon" :size="20" :stroke-width="1.75" />
          <span class="rail-tip" aria-hidden="true">{{ item.label }}</span>
        </RouterLink>
      </li>
    </ul>

    <div class="flex flex-col items-center gap-2">
      <RouterLink
        :to="{ name: settingsNav.name }"
        :aria-label="settingsNav.label"
        :aria-current="route.name === settingsNav.name ? 'page' : undefined"
        data-rail-item
        :class="itemClass(settingsNav.name)"
      >
        <component :is="settingsNav.icon" :size="20" :stroke-width="1.75" />
        <span class="rail-tip" aria-hidden="true">{{ settingsNav.label }}</span>
      </RouterLink>
      <button
        type="button"
        aria-label="Keluar"
        class="rail-item group relative z-[1] grid size-12 place-items-center rounded-inner text-fg-muted transition-colors hover:bg-glass hover:text-expense"
        @click="$emit('logout')"
      >
        <LogOut :size="20" :stroke-width="1.75" />
        <span class="rail-tip" aria-hidden="true">Keluar</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
@reference '@/styles/main.css';

/* One highlight that slides between items (spring), instead of each item toggling its own. */
.rail-pill {
  @apply pointer-events-none absolute top-0 left-0 size-12 rounded-inner border border-glass-border bg-glass-strong;
  box-shadow: inset 0 1px 0 var(--color-glass-border);
  transition: opacity var(--duration-fast) var(--ease-out);
}
.rail-pill.is-ready {
  transition:
    transform var(--duration-slow) var(--ease-spring),
    opacity var(--duration-fast) var(--ease-out);
}
.rail-star {
  @apply absolute top-1/2 -right-[13px] -mt-1 text-accent drop-shadow-star;
}

.rail-tip {
  @apply glass-strong pointer-events-none absolute top-1/2 left-full ml-4 -translate-x-1 -translate-y-1/2 rounded-full bg-bg/80 px-3 py-1.5 text-[13px] font-medium whitespace-nowrap text-fg opacity-0 transition duration-(--duration-fast) ease-out;
}
.rail-item:hover .rail-tip,
.rail-item:focus-visible .rail-tip {
  @apply translate-x-0 opacity-100;
}
</style>
