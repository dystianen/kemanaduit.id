<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { LogOut } from 'lucide-vue-next'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import AppLogo from '@/shared/ui/AppLogo.vue'
import { mainNav, settingsNav } from './nav'

defineEmits<{ logout: [] }>()
const { t } = useI18n()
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
  route.name === name ? 'text-on-accent' : 'text-fg-muted hover:bg-glass hover:text-fg',
]
</script>

<template>
  <nav
    ref="rail"
    class="glass fixed top-[max(1rem,env(safe-area-inset-top))] bottom-[max(1rem,env(safe-area-inset-bottom))] left-4 z-30 hidden w-[72px] flex-col items-center rounded-card py-4 md:flex"
    :aria-label="t('nav.main')"
  >
    <span
      :class="['rail-pill', ready && 'is-ready', !pill && 'opacity-0']"
      :style="pill ? { transform: `translate3d(${pill.x}px, ${pill.y}px, 0)` } : undefined"
      aria-hidden="true"
    />

    <RouterLink
      :to="{ name: 'overview' }"
      class="mb-6 rounded-[30%]"
      :aria-label="t('nav.logoHome')"
    >
      <AppLogo :size="44" />
    </RouterLink>

    <ul class="flex flex-1 flex-col items-center gap-2">
      <li v-for="item in mainNav" :key="item.name">
        <RouterLink
          :to="{ name: item.name }"
          :aria-label="t(item.labelKey)"
          :aria-current="route.name === item.name ? 'page' : undefined"
          data-rail-item
          :class="itemClass(item.name)"
        >
          <component :is="item.icon" :size="20" :stroke-width="1.75" />
          <span class="rail-tip" aria-hidden="true">{{ t(item.labelKey) }}</span>
        </RouterLink>
      </li>
    </ul>

    <div class="flex flex-col items-center gap-2">
      <RouterLink
        :to="{ name: settingsNav.name }"
        :aria-label="t(settingsNav.labelKey)"
        :aria-current="route.name === settingsNav.name ? 'page' : undefined"
        data-rail-item
        :class="itemClass(settingsNav.name)"
      >
        <component :is="settingsNav.icon" :size="20" :stroke-width="1.75" />
        <span class="rail-tip" aria-hidden="true">{{ t(settingsNav.labelKey) }}</span>
      </RouterLink>
      <button
        type="button"
        :aria-label="t('common.logout')"
        class="rail-item group relative z-[1] grid size-12 place-items-center rounded-inner text-fg-muted transition-colors hover:bg-glass hover:text-expense"
        @click="$emit('logout')"
      >
        <LogOut :size="20" :stroke-width="1.75" />
        <span class="rail-tip" aria-hidden="true">{{ t('common.logout') }}</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
@reference '@/styles/main.css';

/*
 * One white tile that slides between items (spring), instead of each item toggling its own.
 * The active item's icon turns dark on it.
 */
.rail-pill {
  @apply pointer-events-none absolute top-0 left-0 size-12 rounded-inner bg-fg;
  transition: opacity var(--duration-fast) var(--ease-out);
}
.rail-pill.is-ready {
  transition:
    transform var(--duration-slow) var(--ease-spring),
    opacity var(--duration-fast) var(--ease-out);
}

.rail-tip {
  @apply glass-strong pointer-events-none absolute top-1/2 left-full ml-4 -translate-x-1 -translate-y-1/2 rounded-full bg-bg/80 px-3 py-1.5 text-[13px] font-medium whitespace-nowrap text-fg opacity-0 transition duration-(--duration-fast) ease-out;
}
.rail-item:hover .rail-tip,
.rail-item:focus-visible .rail-tip {
  @apply translate-x-0 opacity-100;
}
</style>
