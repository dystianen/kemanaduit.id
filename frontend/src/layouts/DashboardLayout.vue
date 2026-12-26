<script setup lang="ts">
import ProgressCelebrator from '@/features/progress/components/ProgressCelebrator.vue'
import { useI18n } from 'vue-i18n'
import { CloudOff } from 'lucide-vue-next'
import { ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useAppConfig } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { syncPushSubscription } from '@/features/settings/lib/push'
import { queryClient } from '@/shared/api/queryClient'
import { usePullToRefresh } from '@/shared/lib/usePullToRefresh'
import { useRefreshOnReturn } from '@/shared/lib/useRefreshOnReturn'
import TxComposer from '@/features/transactions/components/TxComposer.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import { useToast } from '@/shared/ui/useToast'
import AppBackground from './AppBackground.vue'
import BottomNav from './BottomNav.vue'
import PublicLayout from './PublicLayout.vue'
import PullIndicator from './PullIndicator.vue'
import FetchBar from './FetchBar.vue'
import SidebarRail from './SidebarRail.vue'
import { useSidebar } from './useSidebar'
import TopBar from './TopBar.vue'

const session = useSessionStore()
const router = useRouter()
const toast = useToast()
const { t } = useI18n()
const sidebar = useSidebar()

// A device with notifications on re-sends its subscription for whoever is signed in now.
const config = useAppConfig()
watch(
  () => [session.me?.id, config.data.value?.vapid_public_key] as const,
  ([id, key]) => {
    if (id && key) void syncPushSubscription(key)
  },
  { immediate: true },
)

const retrying = ref(false)

/** Pull down at the top on touch screens to refetch everything on screen (no page reload). */
const scrollEl = ref<HTMLElement | null>(null)
const pull = usePullToRefresh(scrollEl, () =>
  Promise.all([queryClient.invalidateQueries(), session.refresh().catch(() => null)]),
)

/* Coming back to the app (e.g. after recording a transaction in Telegram): refetch what's on
 * screen right away, even if it was loaded seconds ago. */
useRefreshOnReturn(() => {
  void queryClient.invalidateQueries()
})

/** The guard lets us in without a session when /me failed with a network/5xx error. */
async function retry() {
  retrying.value = true
  try {
    await session.refresh()
  } catch {
    toast.error(session.loadError ?? t('errors.cannotConnect'))
  } finally {
    retrying.value = false
  }
}

async function logout() {
  try {
    await session.logout()
  } catch {
    toast.error(t('common.logoutFailed'))
  }
  await router.replace({ name: 'login' })
}
</script>

<template>
  <PublicLayout v-if="!session.me">
    <EmptyState
      :title="t('nav.loadFailed')"
      :description="session.loadError ?? t('nav.serverUnreachable')"
      :icon="CloudOff"
    >
      <AppButton :loading="retrying" @click="retry">{{ t('common.retry') }}</AppButton>
    </EmptyState>
  </PublicLayout>
  <template v-else>
    <AppBackground />
    <ProgressCelebrator :user-id="session.me.id" />
    <SidebarRail @logout="logout" />
    <!--
      The dashboard scrolls inside this container, not the document. Mobile browsers slide
      their toolbars away while the document scrolls, which drags every fixed layer (the photo
      backdrop) along with them; with the document never scrolling, the toolbars stay put and
      the backdrop stays still.
    -->
    <FetchBar />
    <PullIndicator
      :distance="pull.distance.value"
      :refreshing="pull.refreshing.value"
      :dragging="pull.dragging.value"
    />
    <div
      id="app-scroll"
      ref="scrollEl"
      :class="[
        'app-scroll fixed inset-0 overflow-y-auto overscroll-y-contain px-4 pb-[calc(7rem+env(safe-area-inset-bottom))] md:pr-6 md:pb-10 md:pl-[104px] lg:pr-8',
        sidebar.expanded.value ? 'lg:pl-[280px]' : 'lg:pl-[112px]',
      ]"
    >
      <div
        :class="['mx-auto w-full max-w-[1440px]', !pull.dragging.value && 'pull-settle']"
        :style="
          pull.distance.value
            ? { transform: `translate3d(0, ${pull.distance.value}px, 0)` }
            : undefined
        "
      >
        <TopBar />
        <main>
          <!--
            Keyed on the route name and the active group: query-only changes (filters) keep the
            page, a group switch crossfades it like a navigation.
          -->
          <RouterView v-slot="{ Component, route }">
            <Transition name="page" mode="out-in">
              <component
                :is="Component"
                :key="`${String(route.name)}:${session.activeGroup?.id}`"
              />
            </Transition>
          </RouterView>
        </main>
      </div>
    </div>
    <!-- Fades content out under the floating bottom bar so nothing peeks out below it. -->
    <div
      class="pointer-events-none fixed inset-x-0 bottom-0 z-20 h-32 bg-linear-to-t from-bg via-bg/85 to-transparent md:hidden"
      aria-hidden="true"
    />
    <BottomNav @logout="logout" />
    <TxComposer />
  </template>
</template>

<style>
/* Follows the desktop sidebar as it expands or collapses. */
.app-scroll {
  transition: padding-left var(--duration-base) var(--ease-out);
}
/* Route transition (global: it targets the routed page's root element): the old page leaves at
 * once and the new one fades in with a short rise, so there is no empty frame in between.
 * Safe to fade because glass panels use no live backdrop-filter. */
/* Content springs back (or to its hold position) when a pull is released. */
.pull-settle {
  transition: transform var(--duration-slow) var(--ease-out);
}

.page-enter-active {
  transition:
    opacity var(--duration-page) var(--ease-out),
    transform var(--duration-page) var(--ease-out);
}
.page-enter-from {
  opacity: 0;
  transform: translateY(10px);
}
</style>
