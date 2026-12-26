<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { LogOut, PanelLeftClose, PanelLeftOpen } from 'lucide-vue-next'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import AppLogo from '@/shared/ui/AppLogo.vue'
import { mainNav, settingsNav } from './nav'
import { useSidebar } from './useSidebar'

defineEmits<{ logout: [] }>()
const { t } = useI18n()
const route = useRoute()
const { expanded, toggle } = useSidebar()

const rail = ref<HTMLElement | null>(null)
/** Box of the single active pill; null hides it (no active rail item). */
const pill = ref<{ x: number; y: number; w: number; h: number } | null>(null)
/** The pill only animates after its first placement, so it never slides in from the top. */
const ready = ref(false)

function place() {
  const el = rail.value?.querySelector<HTMLElement>('[data-rail-item][aria-current="page"]')
  pill.value = el
    ? { x: el.offsetLeft, y: el.offsetTop, w: el.offsetWidth, h: el.offsetHeight }
    : null
}

let observer: ResizeObserver | null = null
onMounted(() => {
  place()
  requestAnimationFrame(() => (ready.value = true))
  // Items move when the rail resizes (window height, expand/collapse): follow them.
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
  'rail-item',
  route.name === name ? 'text-on-accent' : 'text-fg-muted hover:bg-glass hover:text-fg',
]
</script>

<template>
  <nav
    ref="rail"
    :class="['rail glass', expanded && 'is-expanded']"
    :aria-label="t('nav.main')"
    data-test="sidebar"
  >
    <span
      :class="['rail-pill', ready && 'is-ready', !pill && 'opacity-0']"
      :style="
        pill
          ? {
              transform: `translate3d(${pill.x}px, ${pill.y}px, 0)`,
              width: `${pill.w}px`,
              height: `${pill.h}px`,
            }
          : undefined
      "
      aria-hidden="true"
    />

    <RouterLink :to="{ name: 'overview' }" class="rail-brand" :aria-label="t('nav.logoHome')">
      <AppLogo :size="44" />
      <span class="rail-label rail-wordmark">Kemana<span class="text-accent">duit</span></span>
    </RouterLink>

    <ul class="rail-list flex-1">
      <li v-for="item in mainNav" :key="item.name">
        <RouterLink
          :to="{ name: item.name }"
          :aria-label="t(item.labelKey)"
          :aria-current="route.name === item.name ? 'page' : undefined"
          data-rail-item
          :class="itemClass(item.name)"
        >
          <component :is="item.icon" class="shrink-0" :size="20" :stroke-width="1.75" />
          <span class="rail-label">{{ t(item.labelKey) }}</span>
          <span class="rail-tip" aria-hidden="true">{{ t(item.labelKey) }}</span>
        </RouterLink>
      </li>
    </ul>

    <div class="rail-list rail-bottom">
      <RouterLink
        :to="{ name: settingsNav.name }"
        :aria-label="t(settingsNav.labelKey)"
        :aria-current="route.name === settingsNav.name ? 'page' : undefined"
        data-rail-item
        :class="itemClass(settingsNav.name)"
      >
        <component :is="settingsNav.icon" class="shrink-0" :size="20" :stroke-width="1.75" />
        <span class="rail-label">{{ t(settingsNav.labelKey) }}</span>
        <span class="rail-tip" aria-hidden="true">{{ t(settingsNav.labelKey) }}</span>
      </RouterLink>
      <button
        type="button"
        :aria-label="t('common.logout')"
        class="rail-item text-fg-muted hover:bg-glass hover:text-expense"
        @click="$emit('logout')"
      >
        <LogOut class="shrink-0" :size="20" :stroke-width="1.75" />
        <span class="rail-label">{{ t('common.logout') }}</span>
        <span class="rail-tip" aria-hidden="true">{{ t('common.logout') }}</span>
      </button>
      <!-- Expand/collapse: desktop only; below 1024 px the rail stays icons-only. -->
      <button
        type="button"
        :aria-label="expanded ? t('nav.collapse') : t('nav.expand')"
        :aria-expanded="expanded"
        class="rail-item rail-toggle text-fg-subtle hover:bg-glass hover:text-fg"
        data-test="sidebar-toggle"
        @click="toggle"
      >
        <component
          :is="expanded ? PanelLeftClose : PanelLeftOpen"
          class="shrink-0"
          :size="20"
          :stroke-width="1.75"
        />
        <span class="rail-label">{{ t('nav.collapse') }}</span>
        <span class="rail-tip" aria-hidden="true">{{ t('nav.expand') }}</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
@reference '@/styles/main.css';

.rail {
  @apply fixed top-[max(1rem,env(safe-area-inset-top))] bottom-[max(1rem,env(safe-area-inset-bottom))] left-4 z-30 hidden w-[72px] flex-col items-center rounded-card py-4 md:flex;
  transition: width var(--duration-base) var(--ease-out);
}
.rail-brand {
  @apply mb-6 flex shrink-0 items-center gap-3 rounded-[30%];
}
.rail-list {
  @apply flex flex-col items-center gap-2;
}

.rail-item {
  @apply relative z-[1] flex size-12 shrink-0 items-center justify-center rounded-inner transition-colors;
}
.rail-label {
  @apply hidden truncate text-sm font-medium;
}
.rail-toggle {
  @apply hidden;
}
.rail-wordmark {
  @apply font-display text-[1.375rem] font-bold tracking-tight text-fg;
}

/*
 * Short windows: 11 items at 48 px don't fit, so tighten the rail instead of letting the
 * bottom items spill out of the panel; very short ones scroll.
 */
@media (max-height: 780px) {
  .rail {
    @apply py-3;
  }
  .rail-brand {
    @apply mb-3;
  }
  .rail-list {
    @apply gap-1;
  }
  .rail-item {
    @apply size-10;
  }
}
@media (max-height: 600px) {
  .rail {
    @apply overflow-y-auto;
  }
}

/* ≥1024 px: the toggle appears; expanded shows labels and widens the panel. */
@media (width >= 64rem) {
  .rail-toggle {
    @apply flex;
  }
  .rail.is-expanded {
    @apply w-60 items-stretch px-3;
  }
  .rail.is-expanded .rail-brand {
    @apply px-1;
  }
  .rail.is-expanded .rail-list {
    @apply items-stretch;
  }
  .rail.is-expanded .rail-item {
    @apply w-full justify-start gap-3 px-3.5;
  }
  .rail.is-expanded .rail-label {
    @apply block;
  }
  .rail.is-expanded .rail-tip {
    @apply hidden;
  }
}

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
    width var(--duration-base) var(--ease-out),
    height var(--duration-base) var(--ease-out),
    opacity var(--duration-fast) var(--ease-out);
}

.rail-tip {
  @apply surface-raised pointer-events-none absolute top-1/2 left-full ml-4 -translate-x-1 -translate-y-1/2 rounded-full px-3 py-1.5 text-[13px] font-medium whitespace-nowrap text-fg opacity-0 transition duration-(--duration-fast) ease-out;
}
.rail-item:hover .rail-tip,
.rail-item:focus-visible .rail-tip {
  @apply translate-x-0 opacity-100;
}
</style>
