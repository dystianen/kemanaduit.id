<script setup lang="ts">
import { CloudOff } from 'lucide-vue-next'
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import TxComposer from '@/features/transactions/components/TxComposer.vue'
import AppButton from '@/shared/ui/AppButton.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import { useToast } from '@/shared/ui/useToast'
import AppBackground from './AppBackground.vue'
import BottomNav from './BottomNav.vue'
import PublicLayout from './PublicLayout.vue'
import SidebarRail from './SidebarRail.vue'
import TopBar from './TopBar.vue'

const session = useSessionStore()
const router = useRouter()
const toast = useToast()

const retrying = ref(false)

/** The guard lets us in without a session when /me failed with a network/5xx error. */
async function retry() {
  retrying.value = true
  try {
    await session.refresh()
  } catch {
    toast.error(session.loadError ?? 'Tidak dapat terhubung ke server.')
  } finally {
    retrying.value = false
  }
}

async function logout() {
  try {
    await session.logout()
  } catch {
    toast.error('Gagal keluar dari server, sesi lokal sudah dihapus.')
  }
  await router.replace({ name: 'login' })
}
</script>

<template>
  <PublicLayout v-if="!session.me">
    <EmptyState
      title="Tidak dapat memuat data"
      :description="session.loadError ?? 'Server tidak dapat dihubungi.'"
      :icon="CloudOff"
    >
      <AppButton :loading="retrying" @click="retry">Coba lagi</AppButton>
    </EmptyState>
  </PublicLayout>
  <template v-else>
    <AppBackground />
    <SidebarRail @logout="logout" />
    <!--
      The dashboard scrolls inside this container, not the document. Mobile browsers slide
      their toolbars away while the document scrolls, which drags every fixed layer (the photo
      backdrop) along with them; with the document never scrolling, the toolbars stay put and
      the backdrop stays still.
    -->
    <div
      id="app-scroll"
      class="fixed inset-0 overflow-y-auto overscroll-y-contain px-4 pb-[calc(7rem+env(safe-area-inset-bottom))] md:pr-6 md:pb-10 md:pl-[104px] lg:pr-8 lg:pl-[112px]"
    >
      <div class="mx-auto w-full max-w-[1440px]">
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
/* Route transition (global: it targets the routed page's root element). */
.page-enter-active {
  transition:
    opacity var(--duration-page) var(--ease-out),
    transform var(--duration-page) var(--ease-out),
    filter var(--duration-page) var(--ease-out);
}
.page-leave-active {
  transition:
    opacity var(--duration-fast) var(--ease-out),
    transform var(--duration-fast) var(--ease-out);
}
.page-enter-from {
  opacity: 0;
  transform: translateY(8px);
  filter: blur(4px);
}
.page-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}
</style>
