<script setup lang="ts">
import { ChevronRight, LogOut, Menu, Plus } from 'lucide-vue-next'
import { ref } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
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

// TxFormModal arrives in Task 18; until then the FAB opens the transactions page with ?new=1.
function openNewTx() {
  void router.push({ name: 'transactions', query: { new: '1' } })
}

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
    <RouterLink
      v-for="item in left"
      :key="item.name"
      :to="{ name: item.name }"
      :aria-current="route.name === item.name ? 'page' : undefined"
      :class="['tab', route.name === item.name ? 'text-fg' : 'text-fg-muted']"
    >
      <component :is="item.icon" :size="20" :stroke-width="1.75" />
      <span>{{ item.label }}</span>
      <i v-if="route.name === item.name" class="tab-dot" aria-hidden="true" />
    </RouterLink>

    <div class="flex justify-center">
      <button
        type="button"
        class="grid size-14 -translate-y-4 place-items-center rounded-full bg-accent text-bg shadow-accent ring-4 ring-bg/80 transition-transform duration-150 ease-out active:scale-95"
        aria-label="Catat transaksi baru"
        @click="openNewTx"
      >
        <Plus :size="26" :stroke-width="2.25" />
      </button>
    </div>

    <RouterLink
      v-for="item in right"
      :key="item.name"
      :to="{ name: item.name }"
      :aria-current="route.name === item.name ? 'page' : undefined"
      :class="['tab', route.name === item.name ? 'text-fg' : 'text-fg-muted']"
    >
      <component :is="item.icon" :size="20" :stroke-width="1.75" />
      <span>{{ item.label }}</span>
      <i v-if="route.name === item.name" class="tab-dot" aria-hidden="true" />
    </RouterLink>

    <button
      type="button"
      :class="['tab', inMenu(route.name) ? 'text-fg' : 'text-fg-muted']"
      aria-haspopup="dialog"
      :aria-expanded="menuOpen"
      @click="menuOpen = true"
    >
      <Menu :size="20" :stroke-width="1.75" />
      <span>Menu</span>
      <i v-if="inMenu(route.name)" class="tab-dot" aria-hidden="true" />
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
              ? 'glass-strong text-fg'
              : 'bg-glass text-fg hover:bg-glass-strong',
          ]"
          :aria-current="route.name === item.name ? 'page' : undefined"
          @click="go(item.name)"
        >
          <component :is="item.icon" class="text-fg-muted" :size="20" :stroke-width="1.75" />
          <span class="flex-1">{{ item.label }}</span>
          <ChevronRight class="text-fg-subtle" :size="18" :stroke-width="1.75" />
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
  @apply relative flex h-full min-h-11 flex-col items-center justify-center gap-1 rounded-inner text-[11px] font-medium transition-colors;
}
.tab-dot {
  @apply absolute bottom-1.5 size-1 rounded-full bg-accent;
}
</style>
