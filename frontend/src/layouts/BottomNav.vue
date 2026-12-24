<script setup lang="ts">
import { ChevronRight, LogOut, Menu, Plus } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useTxComposer } from '@/features/transactions/composer'
import Modal from '@/shared/ui/Modal.vue'
import { mainNav, settingsNav, type NavItem } from './nav'

const emit = defineEmits<{ logout: [] }>()
const route = useRoute()
const router = useRouter()
const menuOpen = ref(false)

const byName = (n: string) => mainNav.find((i) => i.name === n) as NavItem
const left = [byName('overview'), byName('transactions')]
const right = [byName('summary')]
const menuItems = [byName('wallets'), byName('categories'), byName('groups'), settingsNav]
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
    class="nav-bar fixed inset-x-4 bottom-[calc(env(safe-area-inset-bottom)+0.75rem)] z-30 grid h-[72px] grid-cols-5 gap-1 p-2 md:hidden"
    aria-label="Navigasi utama"
  >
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
      <span>{{ item.label }}</span>
    </RouterLink>

    <div class="flex items-center justify-center">
      <button
        type="button"
        class="fab grid h-full w-full max-w-16 place-items-center rounded-[18px] bg-accent text-on-accent"
        aria-label="Catat transaksi baru"
        aria-haspopup="dialog"
        @click="composer.openNew()"
      >
        <Plus :size="26" :stroke-width="2.25" />
      </button>
    </div>

    <RouterLink
      v-for="item in right"
      :key="item.name"
      :to="{ name: item.name }"
      :aria-current="route.name === item.name ? 'page' : undefined"
      :class="['tab', route.name === item.name ? 'text-on-accent' : 'text-fg-muted']"
    >
      <component :is="item.icon" :size="20" :stroke-width="1.75" />
      <span>{{ item.label }}</span>
    </RouterLink>

    <button
      type="button"
      :class="['tab', inMenu(route.name) ? 'text-on-accent' : 'text-fg-muted']"
      aria-haspopup="dialog"
      :aria-expanded="menuOpen"
      @click="menuOpen = true"
    >
      <Menu :size="20" :stroke-width="1.75" />
      <span>Menu</span>
    </button>
  </nav>

  <Modal :open="menuOpen" title="Menu" @close="menuOpen = false">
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
          <span class="flex-1">{{ item.label }}</span>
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
          <span>Keluar</span>
        </button>
      </li>
    </ul>
  </Modal>
</template>

<style scoped>
@reference '@/styles/main.css';

/*
 * Docked glass bar: denser than the content cards so rows scrolling behind it don't show
 * through, with radii that nest (bar 26px = cell 18px + 8px padding).
 */
.nav-bar {
  @apply rounded-[26px] border border-glass-border;
  background: color-mix(in srgb, var(--color-bg) 82%, transparent);
  backdrop-filter: blur(24px) saturate(140%);
  -webkit-backdrop-filter: blur(24px) saturate(140%);
  box-shadow: 0 12px 32px color-mix(in srgb, var(--color-black) 45%, transparent);
}

.tab {
  @apply relative z-[1] flex h-full min-h-11 flex-col items-center justify-center gap-1 rounded-[18px] text-[11px] font-medium transition-colors;
}

/* One white pill that slides between the five grid cells (spring); the active tab turns dark. */
.tab-indicator {
  @apply pointer-events-none absolute top-2 bottom-2 left-2 rounded-[18px] bg-fg;
  width: calc((100% - 1rem - 4 * 0.25rem) / 5);
  transition:
    transform var(--duration-slow) var(--ease-spring),
    opacity var(--duration-fast) var(--ease-out);
}

/* Lime FAB: the glow shows on hover only. Press: 0.94 → 1 on a spring. */
.fab {
  transition:
    scale var(--duration-base) var(--ease-spring),
    box-shadow var(--duration-fast) var(--ease-out),
    filter var(--duration-fast) var(--ease-out);
}
.fab:hover {
  @apply shadow-accent brightness-105;
}
.fab:active {
  scale: 0.94;
  transition-duration: 80ms;
}
</style>
