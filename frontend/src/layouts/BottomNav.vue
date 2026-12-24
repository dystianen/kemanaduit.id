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
    class="glass-strong fixed inset-x-3 bottom-[max(0.75rem,env(safe-area-inset-bottom))] z-30 grid h-[68px] grid-cols-5 items-center rounded-card bg-bg/40 px-1 md:hidden"
    aria-label="Navigasi utama"
  >
    <span
      :class="['tab-indicator', activeCell < 0 && 'opacity-0']"
      :style="{ transform: `translate3d(${indicatorCell * 100}%, 0, 0)` }"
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

    <div class="flex justify-center">
      <button
        type="button"
        class="fab grid size-14 -translate-y-4 place-items-center rounded-full bg-accent text-on-accent ring-4 ring-bg/80"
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

.tab {
  @apply relative z-[1] flex h-full min-h-11 flex-col items-center justify-center gap-1 rounded-inner text-[11px] font-medium transition-colors;
}

/* One white pill that slides between the five grid cells (spring); the active tab turns dark. */
.tab-indicator {
  @apply pointer-events-none absolute inset-y-2 left-1 rounded-inner bg-fg;
  width: calc((100% - 0.5rem) / 5);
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
