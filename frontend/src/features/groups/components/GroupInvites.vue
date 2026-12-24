<script setup lang="ts">
import { Copy, Link2, Send, Trash2 } from 'lucide-vue-next'
import { computed, ref, useId } from 'vue'
import { ApiError } from '@/shared/api/client'
import type { Invite } from '@/shared/api/types'
import { formatDate } from '@/shared/lib/format'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useCreateInvite, useInvites, useRevokeInvite } from '../api'

/** "Link Undangan" section of a shared group (rendered for the owner only). */
const props = defineProps<{ groupId: number }>()

const toast = useToast()
const gid = computed(() => props.groupId)
const list = useInvites(gid)
const create = useCreateInvite(gid)
const revoke = useRevokeInvite(gid)
const headingId = useId()

const label = ref('')
const error = ref<string | null>(null)

async function onCreate() {
  error.value = null
  try {
    await create.mutateAsync(label.value.trim() || null)
    label.value = ''
    toast.success('Link undangan dibuat.')
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Gagal membuat link. Coba lagi.'
  }
}

/** `25 Des 2026, 17.11` in the browser's local time. */
const expiry = (iso: string) => {
  const t = new Date(iso)
  const hh = String(t.getHours()).padStart(2, '0')
  const mm = String(t.getMinutes()).padStart(2, '0')
  return `${formatDate(iso)}, ${hh}.${mm}`
}

const shareUrl = (i: Invite) =>
  `https://t.me/share/url?url=${encodeURIComponent(i.url)}&text=${encodeURIComponent('Gabung ke grup CashTracker kita')}`

/** URL inputs per invite token (for the clipboard fallback). */
const urlInputs = new Map<string, HTMLInputElement>()
function setUrlInput(token: string, el: unknown) {
  if (el instanceof HTMLInputElement) urlInputs.set(token, el)
  else urlInputs.delete(token)
}

async function copy(i: Invite) {
  try {
    await navigator.clipboard.writeText(i.url)
    toast.success('Link disalin.')
  } catch {
    // Clipboard blocked (insecure context / permissions): select the text for a manual copy.
    const input = urlInputs.get(i.token)
    input?.focus()
    input?.select()
    toast.show('Tekan Ctrl+C / ⌘C untuk menyalin link.')
  }
}

const pendingRevoke = ref<Invite | null>(null)
async function confirmRevoke() {
  const i = pendingRevoke.value
  if (!i) return
  try {
    await revoke.mutateAsync(i.token)
    pendingRevoke.value = null
    toast.success('Link undangan dicabut.')
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Gagal mencabut link. Coba lagi.')
  }
}
</script>

<template>
  <GlassCard as="section" padding="none" class="p-4 md:p-6" :aria-labelledby="headingId">
    <h3 :id="headingId" class="font-sans text-base font-semibold tracking-normal text-fg">
      Link Undangan
    </h3>
    <p class="mt-1 text-sm leading-relaxed text-fg-muted" data-test="invite-note">
      Kirim link ini ke orang yang diundang, jangan dibuka sendiri: siapa pun yang memakainya lebih
      dulu menjadi anggota.
    </p>

    <form
      class="mt-4 flex flex-col gap-3 sm:flex-row sm:items-end"
      data-test="invite-form"
      novalidate
      @submit.prevent="onCreate"
    >
      <AppInput
        v-model="label"
        class="sm:flex-1"
        label="Untuk siapa? (opsional)"
        data-test="invite-label"
        placeholder="mis. Ibu"
        maxlength="100"
        autocomplete="off"
      />
      <AppButton type="submit" variant="accent" :loading="create.isPending.value">
        <Link2 :size="18" :stroke-width="1.75" aria-hidden="true" />
        Buat link baru
      </AppButton>
    </form>
    <FormAlert v-if="error" class="mt-3" :message="error" />

    <div v-if="list.isPending.value" class="mt-5 flex flex-col gap-3" aria-busy="true">
      <Skeleton v-for="i in 2" :key="i" class="h-28" rounded="inner" />
    </div>
    <p v-else-if="list.isError.value" class="mt-5 text-sm text-expense" role="alert">
      {{ list.error.value?.message ?? 'Gagal memuat link undangan.' }}
    </p>
    <p v-else-if="!list.data.value?.length" class="mt-5 text-sm text-fg-subtle">
      Belum ada link aktif.
    </p>
    <ul v-else class="mt-5 flex flex-col gap-3" aria-label="Link undangan aktif">
      <li
        v-for="i in list.data.value"
        :key="i.token"
        data-test="invite-row"
        class="flex flex-col gap-3 rounded-inner border border-glass-border bg-glass p-4"
      >
        <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
          <p class="min-w-0 truncate text-[15px] font-semibold text-fg">
            {{ i.label ?? 'Tanpa label' }}
          </p>
          <p class="text-xs text-fg-subtle">Berlaku sampai {{ expiry(i.expires_at) }}</p>
        </div>
        <input
          :value="i.url"
          :ref="(el) => setUrlInput(i.token, el)"
          data-test="invite-url"
          readonly
          :aria-label="`Link undangan ${i.label ?? ''}`.trim()"
          class="h-11 w-full min-w-0 truncate rounded-control border border-glass-border bg-glass-strong px-3 text-sm text-fg-muted focus:border-accent focus:outline-none"
          @focus="($event.target as HTMLInputElement).select()"
        />
        <div class="flex flex-wrap gap-2">
          <AppButton size="sm" variant="ghost" @click="copy(i)">
            <Copy :size="16" :stroke-width="1.75" aria-hidden="true" />
            Salin
          </AppButton>
          <AppButton size="sm" variant="ghost" :href="shareUrl(i)">
            <Send :size="16" :stroke-width="1.75" aria-hidden="true" />
            Bagikan ke Telegram
          </AppButton>
          <AppButton
            size="sm"
            variant="ghost"
            class="hover:text-expense sm:ml-auto"
            aria-haspopup="dialog"
            @click="pendingRevoke = i"
          >
            <Trash2 :size="16" :stroke-width="1.75" aria-hidden="true" />
            Cabut
          </AppButton>
        </div>
      </li>
    </ul>

    <ConfirmDialog
      :open="pendingRevoke != null"
      title="Cabut link undangan?"
      message="Link ini tidak bisa dipakai lagi untuk bergabung."
      confirm-label="Cabut"
      :loading="revoke.isPending.value"
      @confirm="confirmRevoke"
      @cancel="pendingRevoke = null"
    />
  </GlassCard>
</template>
