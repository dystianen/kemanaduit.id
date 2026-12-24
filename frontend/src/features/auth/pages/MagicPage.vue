<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { CircleAlert } from 'lucide-vue-next'
import { onMounted, ref } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import PublicLayout from '@/layouts/PublicLayout.vue'
import { ApiError } from '@/shared/api/client'
import AppLogo from '@/shared/ui/AppLogo.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useSessionStore } from '../store'

const route = useRoute()
const router = useRouter()
const session = useSessionStore()
const { t } = useI18n()
const error = ref<string | null>(null)

onMounted(async () => {
  const token = typeof route.query.token === 'string' ? route.query.token : ''
  if (!token) {
    error.value = t('auth.magic.incomplete')
    return
  }
  try {
    await session.loginMagic(token)
    await router.replace({ name: 'overview' })
  } catch (e) {
    error.value =
      e instanceof ApiError && e.status !== 0 && e.status < 500
        ? t('auth.magic.invalid')
        : e instanceof ApiError
          ? e.message
          : t('auth.loginFailed')
  }
})
</script>

<template>
  <PublicLayout>
    <GlassCard padding="lg" class="flex flex-col items-center text-center">
      <template v-if="!error">
        <AppLogo :size="56" class="animate-pulse" />
        <h1 class="mt-6 text-2xl text-fg">{{ t('auth.magic.wait') }}</h1>
        <p class="mt-2 text-[15px] text-fg-muted" role="status">
          {{ t('auth.magic.verifying') }}
        </p>
      </template>
      <template v-else>
        <span
          class="grid size-14 place-items-center rounded-full bg-expense/15 text-expense"
          aria-hidden="true"
        >
          <CircleAlert :size="28" :stroke-width="1.75" />
        </span>
        <h1 class="mt-6 text-2xl text-fg">{{ t('auth.magic.failed') }}</h1>
        <p class="mt-2 text-[15px] leading-relaxed text-fg-muted" role="alert">{{ error }}</p>
        <RouterLink
          :to="{ name: 'login' }"
          class="mt-8 inline-flex h-12 items-center rounded-full bg-fg px-6 font-semibold text-on-accent transition-[filter,scale] hover:brightness-95 active:scale-[0.97]"
        >
          {{ t('auth.magic.toLogin') }}
        </RouterLink>
      </template>
    </GlassCard>
  </PublicLayout>
</template>
