<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ChevronRight, LogOut, Menu, Plus } from 'lucide-vue-next'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useTxComposer } from '@/features/transactions/composer'
import Modal from '@/shared/ui/Modal.vue'
import { mainNav, settingsNav, type NavItem } from './nav'

const emit = defineEmits<{ logout: [] }>()
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const menuOpen = ref(false)

const byName = (n: string) => mainNav.find((i) => i.name === n) as NavItem
const left = [byName('overview'), byName('transactions')]
const right = [byName('summary')]
const menuItems = [
  byName('recurring'),
  byName('goals'),
  byName('debts'),
  byName('wallets'),
  byName('categories'),
  byName('groups'),
  settingsNav,
]
const inMenu = (name: unknown) => menuItems.some((i) => i.name === name)

const composer = useTxComposer()

/** Grid cell (0–4) of the active tab; the FAB owns cell 2. -1 hides the indicator. */
const activeCell = computed(() => {
  const n = route.name
  if (n === 'overview') return 0
  if (n === 'transactions') return 1
  if (n === 'summary') return 3
  return inMenu(n) ? 4 : -1
})
/** Last active cell: on a route with no tab the indicator fades out in place. */
const indicatorCell = ref(0)
watch(
  activeCell,
  (c) => {
    if (c >= 0) indicatorCell.value = c
  },
  { immediate: true },
)

/*
 * Bar outline with a raised hump in the middle for the add button. The path is rebuilt from
 * the measured width (the hump must stay round, so it can't be a stretched SVG), and the same
 * path clips the glass surface so the backdrop blur follows the curve.
 */
const BAR_TOP = 24 // y where the flat bar starts; the hump rises above it to y = 0
const HEIGHT = 96
const RADIUS = 26
const HUMP = 72 // half-width of the hump at its base
const navEl = ref<HTMLElement | null>(null)
const width = ref(343)
let observer: ResizeObserver | null = null

onMounted(() => {
  const el = navEl.value
  if (!el) return
  width.value = el.offsetWidth
  if (typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver(([entry]) => {
      if (entry) width.value = entry.contentRect.width
    })
    observer.observe(el)
  }
})
onBeforeUnmount(() => observer?.disconnect())

const outline = computed(() => {
  const w = width.value
  const c = w / 2
  const t = BAR_TOP
  const r = RADIUS
  const h = HEIGHT
  return [
    `M ${r} ${t}`,
    `L ${c - HUMP} ${t}`,
    `C ${c - HUMP * 0.58} ${t} ${c - HUMP * 0.6} 0 ${c} 0`,
    `C ${c + HUMP * 0.6} 0 ${c + HUMP * 0.58} ${t} ${c + HUMP} ${t}`,
    `L ${w - r} ${t}`,
    `A ${r} ${r} 0 0 1 ${w} ${t + r}`,
    `L ${w} ${h - r}`,
    `A ${r} ${r} 0 0 1 ${w - r} ${h}`,
    `L ${r} ${h}`,
    `A ${r} ${r} 0 0 1 0 ${h - r}`,
    `L 0 ${t + r}`,
    `A ${r} ${r} 0 0 1 ${r} ${t}`,
    'Z',
  ].join(' ')
})

async function go(name: string) {
  menuOpen.value = false
  await router.push({ name })
}

function logout() {
  menuOpen.value = false
  emit('logout')
}
</script>

<template>
  <nav
    ref="navEl"
    class="fixed inset-x-4 bottom-[calc(env(safe-area-inset-bottom)+0.5rem)] z-30 h-[96px] md:hidden"
    :aria-label="t('nav.main')"
  >
    <!-- Glass surface clipped to the outline, plus the hairline border drawn on top. -->
    <div class="nav-surface absolute inset-0" :style="{ clipPath: `path('${outline}')` }" />
    <svg
      class="pointer-events-none absolute inset-0 overflow-visible"
      :width="width"
      :height="HEIGHT"
      aria-hidden="true"
    >
      <path :d="outline" class="nav-outline" />
    </svg>

    <div class="absolute inset-x-0 bottom-0 top-[24px] grid grid-cols-5 gap-1 p-2">
      <span
        :class="['tab-indicator', activeCell < 0 && 'opacity-0']"
        :style="{ transform: `translate3d(calc(${indicatorCell} * (100% + 0.25rem)), 0, 0)` }"
        aria-hidden="true"
      />
      <RouterLink
        v-for="item in left"
        :key="item.name"
        :to="{ name: item.name }"
        :aria-current="route.name === item.name ? 'page' : undefined"
        :class="['tab', route.name === item.name ? 'text-on-accent' : 'text-fg-muted']"
      >
        <component :is="item.icon" :size="20" :stroke-width="1.75" />
        <span>{{ t(item.shortKey ?? item.labelKey) }}</span>
      </RouterLink>

      <!-- Label under the raised add button; the icon slot is covered by the button. -->
      <div class="tab pointer-events-none text-fg" aria-hidden="true">
        <span class="h-5" />
        <span>{{ t('nav.record') }}</span>
      </div>

      <RouterLink
        v-for="item in right"
        :key="item.name"
        :to="{ name: item.name }"
        :aria-current="route.name === item.name ? 'page' : undefined"
        :class="['tab', route.name === item.name ? 'text-on-accent' : 'text-fg-muted']"
      >
        <component :is="item.icon" :size="20" :stroke-width="1.75" />
        <span>{{ t(item.shortKey ?? item.labelKey) }}</span>
      </RouterLink>

      <button
        type="button"
        :class="['tab', inMenu(route.name) ? 'text-on-accent' : 'text-fg-muted']"
        aria-haspopup="dialog"
        :aria-expanded="menuOpen"
        @click="menuOpen = true"
      >
        <Menu :size="20" :stroke-width="1.75" />
        <span>{{ t('nav.menu') }}</span>
      </button>
    </div>

    <button
      type="button"
      class="fab absolute top-1.5 left-1/2 grid size-[58px] -translate-x-1/2 place-items-center rounded-full bg-accent text-on-accent"
      :aria-label="t('nav.recordNew')"
      aria-haspopup="dialog"
      @click="composer.openNew()"
    >
      <Plus :size="28" :stroke-width="2.25" />
    </button>
  </nav>

  <Modal :open="menuOpen" :title="t('nav.menu')" @close="menuOpen = false">
    <ul class="flex flex-col gap-2">
      <li v-for="item in menuItems" :key="item.name">
        <button
          type="button"
          :class="[
            'flex h-14 w-full items-center gap-3 rounded-inner px-4 text-left text-[15px] font-medium transition-colors',
            route.name === item.name
              ? 'bg-fg text-on-accent'
              : 'bg-glass text-fg hover:bg-glass-strong',
          ]"
          :aria-current="route.name === item.name ? 'page' : undefined"
          @click="go(item.name)"
        >
          <component
            :is="item.icon"
            :class="route.name === item.name ? 'text-on-accent' : 'text-fg-muted'"
            :size="20"
            :stroke-width="1.75"
          />
          <span class="flex-1">{{ t(item.labelKey) }}</span>
          <ChevronRight
            :class="route.name === item.name ? 'text-on-accent/60' : 'text-fg-subtle'"
            :size="18"
            :stroke-width="1.75"
          />
        </button>
      </li>
      <li class="mt-2">
        <button
          type="button"
          class="flex h-14 w-full items-center gap-3 rounded-inner px-4 text-left text-[15px] font-medium text-expense transition-colors hover:bg-glass"
          @click="logout"
        >
          <LogOut :size="20" :stroke-width="1.75" />
          <span>{{ t('common.logout') }}</span>
        </button>
      </li>
    </ul>
  </Modal>
</template>

<style scoped>
@reference '@/styles/main.css';

/* Glass bar: denser than the content cards so rows scrolling behind it don't show through. */
/*
 * Lifted graphite bar: a touch lighter than the page so the hump reads against the dark
 * backdrop, and dense enough that rows scrolling behind it don't show through.
 */
.nav-surface {
  background:
    linear-gradient(
      color-mix(in srgb, var(--color-white) 7%, transparent),
      color-mix(in srgb, var(--color-white) 4%, transparent)
    ),
    color-mix(in srgb, var(--color-bg) 94%, transparent);
}

.nav-outline {
  fill: none;
  stroke: color-mix(in srgb, var(--color-white) 12%, transparent);
  stroke-width: 1;
}

.tab {
  @apply relative z-[1] flex h-full min-h-11 flex-col items-center justify-center gap-1 rounded-[18px] text-[11px] [&>span:last-child]:max-w-full [&>span:last-child]:truncate [&>span:last-child]:px-1 font-medium transition-colors;
}

/* One white pill that slides between the five grid cells (spring); the active tab turns dark. */
.tab-indicator {
  @apply pointer-events-none absolute top-2 bottom-2 left-2 rounded-[18px] bg-fg;
  width: calc((100% - 1rem - 4 * 0.25rem) / 5);
  transition:
    transform var(--duration-slow) var(--ease-spring),
    opacity var(--duration-fast) var(--ease-out);
}

/* Raised lime add button: soft lime glow below it, a subtle inner highlight on top. */
.fab {
  box-shadow:
    0 10px 28px color-mix(in srgb, var(--color-accent) 38%, transparent),
    inset 0 1px 0 color-mix(in srgb, var(--color-white) 45%, transparent);
  transition:
    scale var(--duration-base) var(--ease-spring),
    box-shadow var(--duration-fast) var(--ease-out),
    filter var(--duration-fast) var(--ease-out);
}
.fab:hover {
  @apply brightness-105;
}
.fab:active {
  scale: 0.92;
  transition-duration: 80ms;
}
</style>
