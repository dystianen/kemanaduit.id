<script setup lang="ts">
import { LogOut } from 'lucide-vue-next'
import { RouterLink, useRoute } from 'vue-router'
import AppLogo from '@/shared/ui/AppLogo.vue'
import { mainNav, settingsNav } from './nav'

defineEmits<{ logout: [] }>()
const route = useRoute()
</script>

<template>
  <nav
    class="glass fixed top-4 bottom-4 left-4 z-30 hidden w-[72px] flex-col items-center rounded-card py-4 md:flex"
    aria-label="Navigasi utama"
  >
    <RouterLink
      :to="{ name: 'overview' }"
      class="mb-6 rounded-[30%]"
      aria-label="CashTracker — Overview"
    >
      <AppLogo :size="44" />
    </RouterLink>

    <ul class="flex flex-1 flex-col items-center gap-2">
      <li v-for="item in mainNav" :key="item.name">
        <RouterLink
          :to="{ name: item.name }"
          :aria-label="item.label"
          :aria-current="route.name === item.name ? 'page' : undefined"
          :class="[
            'rail-item group relative grid size-12 place-items-center rounded-inner transition-colors',
            route.name === item.name
              ? 'glass-strong text-fg'
              : 'text-fg-muted hover:bg-glass hover:text-fg',
          ]"
        >
          <component :is="item.icon" :size="20" :stroke-width="1.75" />
          <span
            v-if="route.name === item.name"
            class="absolute top-1/2 -right-[11px] size-1.5 -translate-y-1/2 rounded-full bg-accent"
            aria-hidden="true"
          />
          <span class="rail-tip" aria-hidden="true">{{ item.label }}</span>
        </RouterLink>
      </li>
    </ul>

    <div class="flex flex-col items-center gap-2">
      <RouterLink
        :to="{ name: settingsNav.name }"
        :aria-label="settingsNav.label"
        :aria-current="route.name === settingsNav.name ? 'page' : undefined"
        :class="[
          'rail-item group relative grid size-12 place-items-center rounded-inner transition-colors',
          route.name === settingsNav.name
            ? 'glass-strong text-fg'
            : 'text-fg-muted hover:bg-glass hover:text-fg',
        ]"
      >
        <component :is="settingsNav.icon" :size="20" :stroke-width="1.75" />
        <span class="rail-tip" aria-hidden="true">{{ settingsNav.label }}</span>
      </RouterLink>
      <button
        type="button"
        aria-label="Keluar"
        class="rail-item group relative grid size-12 place-items-center rounded-inner text-fg-muted transition-colors hover:bg-glass hover:text-expense"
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

.rail-tip {
  @apply glass-strong pointer-events-none absolute top-1/2 left-full ml-4 -translate-x-1 -translate-y-1/2 rounded-full bg-bg/80 px-3 py-1.5 text-[13px] font-medium whitespace-nowrap text-fg opacity-0 transition duration-150 ease-out;
}
.rail-item:hover .rail-tip,
.rail-item:focus-visible .rail-tip {
  @apply translate-x-0 opacity-100;
}
</style>
