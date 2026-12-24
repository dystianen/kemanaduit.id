<script setup lang="ts">
import { useRouter } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import { useToast } from '@/shared/ui/useToast'
import AppBackground from './AppBackground.vue'
import BottomNav from './BottomNav.vue'
import SidebarRail from './SidebarRail.vue'
import TopBar from './TopBar.vue'

const session = useSessionStore()
const router = useRouter()
const toast = useToast()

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
  <AppBackground />
  <SidebarRail @logout="logout" />
  <div
    class="px-4 pb-[calc(7rem+env(safe-area-inset-bottom))] md:pr-6 md:pb-10 md:pl-[104px] lg:pr-8 lg:pl-[112px]"
  >
    <div class="mx-auto w-full max-w-[1440px]">
      <TopBar />
      <main>
        <RouterView v-slot="{ Component }">
          <Transition
            mode="out-in"
            enter-active-class="transition duration-200 ease-out"
            enter-from-class="translate-y-1 opacity-0"
          >
            <component :is="Component" />
          </Transition>
        </RouterView>
      </main>
    </div>
  </div>
  <BottomNav @logout="logout" />
</template>
