<script setup lang="ts">
import { CloudOff, LinkIcon, Users } from 'lucide-vue-next'
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAppConfig } from '@/features/auth/api'
import DevLoginForm from '@/features/auth/components/DevLoginForm.vue'
import TelegramLoginButton from '@/features/auth/components/TelegramLoginButton.vue'
import { useSessionStore } from '@/features/auth/store'
import PublicLayout from '@/layouts/PublicLayout.vue'
import { ApiError } from '@/shared/api/client'
import AppButton from '@/shared/ui/AppButton.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useAcceptInvite, useInvitePreview } from '../api'

const route = useRoute()
const router = useRouter()
const session = useSessionStore()
const toast = useToast()

const token = computed(() => String(route.params.token ?? ''))
const preview = useInvitePreview(token)
const accept = useAcceptInvite()

/** The route is public, so the session is checked here (logged-out visitors are fine). */
const sessionChecked = ref(session.me != null)
onMounted(async () => {
  try {
    await session.load()
  } catch {
    // Network/5xx: treat as logged out; the login form is still usable.
  } finally {
    sessionChecked.value = true
  }
})

const config = useAppConfig()
const loginRequired = computed(() => sessionChecked.value && !session.me)

/** Unknown token (404) looks the same as a used/expired/revoked one. */
const invalid = computed(
  () =>
    (preview.isError.value &&
      preview.error.value instanceof ApiError &&
      preview.error.value.status === 404) ||
    (preview.data.value != null && preview.data.value.status !== 'valid'),
)
const loadFailed = computed(() => preview.isError.value && !invalid.value)

const error = ref<string | null>(null)

async function join() {
  error.value = null
  try {
    const group = await accept.mutateAsync(token.value)
    toast.success(`Kamu bergabung ke grup ${group.name}.`)
    await router.replace('/dashboard')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Gagal bergabung. Coba lagi.'
  }
}
</script>

<template>
  <PublicLayout>
    <GlassCard padding="lg" class="flex flex-col items-center text-center">
      <div v-if="preview.isPending.value" class="flex w-full flex-col items-center gap-4">
        <Skeleton class="size-16" rounded="inner" />
        <Skeleton class="h-8 w-64 max-w-full" />
        <Skeleton class="h-5 w-48 max-w-full" />
        <Skeleton class="mt-4 h-12 w-full" rounded="control" />
      </div>

      <template v-else-if="invalid">
        <div
          class="grid size-16 place-items-center rounded-inner border border-glass-border bg-glass-strong text-expense"
          aria-hidden="true"
        >
          <LinkIcon :size="28" :stroke-width="1.75" />
        </div>
        <h1 class="mt-6 text-[24px] leading-tight text-fg" data-test="invite-invalid">
          Link undangan sudah tidak berlaku.
        </h1>
        <p class="mt-2 max-w-xs text-[15px] leading-relaxed text-fg-muted">
          Minta pemilik grup membuat link baru untukmu.
        </p>
        <AppButton class="mt-8" variant="ghost" to="/">Ke beranda</AppButton>
      </template>

      <template v-else-if="loadFailed">
        <div
          class="grid size-16 place-items-center rounded-inner border border-glass-border bg-glass-strong text-accent"
          aria-hidden="true"
        >
          <CloudOff :size="28" :stroke-width="1.75" />
        </div>
        <h1 class="mt-6 text-[24px] leading-tight text-fg">Gagal memuat undangan</h1>
        <p class="mt-2 max-w-xs text-[15px] leading-relaxed text-fg-muted">
          {{ preview.error.value?.message ?? 'Periksa koneksi lalu coba lagi.' }}
        </p>
        <AppButton class="mt-8" :loading="preview.isFetching.value" @click="preview.refetch()">
          Coba lagi
        </AppButton>
      </template>

      <template v-else-if="preview.data.value">
        <div
          class="grid size-16 place-items-center rounded-inner border border-glass-border bg-accent/15 text-accent"
          aria-hidden="true"
        >
          <Users :size="28" :stroke-width="1.75" />
        </div>
        <p class="mt-6 text-xs font-semibold tracking-wider text-accent uppercase">Undangan Grup</p>
        <h1 class="mt-2 text-[26px] leading-tight text-fg [overflow-wrap:anywhere]">
          {{ preview.data.value.inviter_name }} mengundangmu ke grup
          {{ preview.data.value.group_name }}
        </h1>
        <p class="mt-2 max-w-xs text-[15px] leading-relaxed text-fg-muted">
          Catat dan pantau keuangan bersama di CashTracker.
        </p>

        <div class="mt-8 flex w-full flex-col gap-4">
          <Skeleton v-if="!sessionChecked" class="h-14 w-full" rounded="control" />

          <template v-else-if="session.me">
            <AppButton
              variant="accent"
              size="lg"
              block
              :loading="accept.isPending.value"
              @click="join"
            >
              Gabung
            </AppButton>
            <p class="text-sm text-fg-subtle">
              Masuk sebagai
              <span class="font-semibold text-fg-muted">{{ session.me.display_name }}</span>
            </p>
          </template>

          <template v-else-if="loginRequired">
            <p class="text-[15px] text-fg-muted">Masuk dulu untuk bergabung.</p>
            <Skeleton v-if="config.isPending.value" class="mx-auto h-12 w-60" rounded="control" />
            <p v-else-if="config.isError.value" class="text-sm text-expense" role="alert">
              Tidak dapat memuat konfigurasi server.
            </p>
            <TelegramLoginButton
              v-else
              :bot-username="config.data.value?.bot_username ?? ''"
              @error="error = $event"
            />
            <DevLoginForm
              v-if="config.data.value?.dev_login"
              class="mt-2"
              @error="error = $event"
            />
          </template>

          <FormAlert v-if="error" class="text-left" :message="error" />
        </div>
      </template>
    </GlassCard>
  </PublicLayout>
</template>
