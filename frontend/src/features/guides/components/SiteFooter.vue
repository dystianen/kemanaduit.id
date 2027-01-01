<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { guides } from '../content'

const { t } = useI18n()
const year = new Date().getFullYear()
</script>

<template>
  <footer
    class="site-footer border-t border-glass-border py-10 pb-[max(2.5rem,env(safe-area-inset-bottom))] text-sm text-fg-subtle"
  >
    <div class="grid gap-8 sm:grid-cols-[1fr_auto]">
      <div class="max-w-md">
        <p class="font-display text-base text-fg">kemanaduit.id</p>
        <p class="mt-2 leading-relaxed">{{ t('landing.footer') }}</p>
        <p class="mt-4">© {{ year }} Kemanaduit</p>
      </div>
      <nav aria-labelledby="footer-guides" lang="id">
        <p id="footer-guides" class="font-semibold text-fg-muted">Panduan</p>
        <ul class="mt-3 grid gap-2">
          <li v-for="g in guides" :key="g.path">
            <RouterLink :to="g.path" class="hover:text-fg">{{ g.linkLabel }}</RouterLink>
          </li>
        </ul>
      </nav>
    </div>
  </footer>
</template>
