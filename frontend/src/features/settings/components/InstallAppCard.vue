<script setup lang="ts">
import { CircleCheck, Download, Share, ShieldAlert, Smartphone } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useInstallPrompt } from '@/shared/lib/useInstallPrompt'
import AppButton from '@/shared/ui/AppButton.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useToast } from '@/shared/ui/useToast'

const pwa = useInstallPrompt()
const toast = useToast()
const installing = ref(false)

type State = 'installed' | 'prompt' | 'ios' | 'insecure' | 'unsupported'
const state = computed<State>(() => {
  if (pwa.installed.value || pwa.isStandalone.value) return 'installed'
  if (pwa.canInstall.value) return 'prompt'
  if (pwa.isIos) return 'ios'
  return pwa.isSecure ? 'unsupported' : 'insecure'
})

async function install() {
  installing.value = true
  try {
    const outcome = await pwa.install()
    if (outcome === 'accepted') toast.success('Northstar sedang dipasang.')
  } catch {
    toast.error('Gagal membuka dialog install. Coba lagi.')
  } finally {
    installing.value = false
  }
}
</script>

<template>
  <GlassCard as="section" padding="none" class="p-5 md:p-6" aria-labelledby="install-heading">
    <h2 id="install-heading" class="text-xl text-fg">Install Aplikasi</h2>

    <div
      v-if="state === 'installed'"
      class="mt-4 flex items-center gap-3 rounded-inner border border-glass-border bg-glass px-4 py-3"
      data-test="install-installed"
    >
      <span
        class="grid size-10 shrink-0 place-items-center rounded-full bg-accent/15 text-accent"
        aria-hidden="true"
      >
        <CircleCheck :size="18" :stroke-width="1.75" />
      </span>
      <p class="text-sm text-fg">Northstar sudah terpasang di perangkat ini.</p>
    </div>

    <template v-else-if="state === 'prompt'">
      <p class="mt-1 text-sm text-fg-muted" data-test="install-prompt">
        Pasang Northstar di layar utama supaya bisa dibuka seperti aplikasi, tanpa browser.
      </p>
      <AppButton
        class="mt-4"
        variant="primary"
        :loading="installing"
        data-test="install-button"
        @click="install"
      >
        <Download :size="18" :stroke-width="1.75" aria-hidden="true" />
        Install Northstar
      </AppButton>
    </template>

    <template v-else-if="state === 'ios'">
      <p class="mt-1 text-sm text-fg-muted">
        Pasang Northstar di layar utama supaya bisa dibuka seperti aplikasi.
      </p>
      <ol class="mt-4 flex flex-col gap-2 text-sm text-fg" data-test="install-ios">
        <li class="flex items-start gap-3">
          <Share
            class="mt-0.5 shrink-0 text-accent"
            :size="18"
            :stroke-width="1.75"
            aria-hidden="true"
          />
          <span>Tap tombol Share (kotak dengan panah ke atas) di Safari</span>
        </li>
        <li class="flex items-start gap-3">
          <Smartphone
            class="mt-0.5 shrink-0 text-accent"
            :size="18"
            :stroke-width="1.75"
            aria-hidden="true"
          />
          <span>Pilih 'Add to Home Screen'</span>
        </li>
        <li class="flex items-start gap-3">
          <CircleCheck
            class="mt-0.5 shrink-0 text-accent"
            :size="18"
            :stroke-width="1.75"
            aria-hidden="true"
          />
          <span>Tap 'Add'</span>
        </li>
      </ol>
    </template>

    <p
      v-else-if="state === 'insecure'"
      class="mt-3 flex items-start gap-3 text-sm text-fg-muted"
      data-test="install-insecure"
    >
      <ShieldAlert
        class="mt-0.5 shrink-0 text-fg-subtle"
        :size="18"
        :stroke-width="1.75"
        aria-hidden="true"
      />
      <span>
        Install hanya tersedia lewat alamat HTTPS. Buka Northstar dari domain https atau localhost.
      </span>
    </p>

    <p v-else class="mt-1 text-sm text-fg-muted" data-test="install-unsupported">
      Browser ini belum menawarkan install. Buka Northstar di Chrome atau Edge, atau pakai menu
      browser → "Install app" / "Add to Home screen".
    </p>
  </GlassCard>
</template>
