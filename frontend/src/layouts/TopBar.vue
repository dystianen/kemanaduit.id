<script setup lang="ts">
import { Send } from 'lucide-vue-next'
import { computed } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useAppConfig } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import GroupSwitcher from '@/features/groups/components/GroupSwitcher.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import { telegramUrl } from './nav'

const route = useRoute()
const session = useSessionStore()
const config = useAppConfig()

const botUrl = computed(() =>
  config.data.value?.bot_username ? telegramUrl(config.data.value.bot_username) : null,
)
const initials = computed(() => {
  const words = (session.me?.display_name ?? '').trim().split(/\s+/).filter(Boolean)
  return (
    words.length > 1 ? words[0][0] + words[1][0] : (words[0] ?? '?').slice(0, 2)
  ).toUpperCase()
})
</script>

<template>
  <header
    class="flex flex-wrap items-center gap-3 pt-[max(1rem,env(safe-area-inset-top))] pb-5 md:flex-nowrap md:gap-4 md:pt-6 md:pb-7"
  >
    <h1
      class="order-last w-full truncate text-[28px] leading-tight text-fg md:order-first md:w-auto md:flex-1 lg:text-[32px]"
    >
      {{ route.meta.title }}
    </h1>
    <GroupSwitcher class="min-w-0 flex-1 md:flex-none" />
    <template v-if="botUrl">
      <div class="hidden shrink-0 lg:block">
        <AppButton :href="botUrl" variant="primary" size="sm">
          <Send :size="18" :stroke-width="1.75" aria-hidden="true" />
          Catat via Telegram
        </AppButton>
      </div>
      <a
        :href="botUrl"
        target="_blank"
        rel="noopener noreferrer"
        class="glass hidden size-11 shrink-0 place-items-center rounded-full text-fg transition-[background-color,scale] hover:bg-glass-strong active:scale-[0.97] md:grid lg:hidden"
        aria-label="Catat via Telegram"
      >
        <Send :size="18" :stroke-width="1.75" />
      </a>
    </template>
    <RouterLink
      :to="{ name: 'settings' }"
      class="grid size-11 shrink-0 place-items-center rounded-full bg-linear-to-br from-aurora-2 to-aurora-3 font-display text-sm font-semibold text-fg ring-2 ring-glass-border transition-shadow hover:shadow-accent"
      :aria-label="`Akun: ${session.me?.display_name ?? ''}`"
      :title="session.me?.display_name"
    >
      {{ initials }}
    </RouterLink>
  </header>
</template>
