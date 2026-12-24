<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Copy, Link2, Send, Trash2 } from 'lucide-vue-next'
import { computed, ref, useId } from 'vue'
import { ApiError } from '@/shared/api/client'
import type { Invite } from '@/shared/api/types'
import { currentLocale } from '@/shared/i18n'
import { formatDate } from '@/shared/lib/format'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useCreateInvite, useInvites, useRevokeInvite } from '../api'

/** "Link Undangan" / "Invite links" section of a shared group (rendered for the owner only). */
const props = defineProps<{ groupId: number }>()

const toast = useToast()
const { t } = useI18n()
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
    toast.success(t('groups.invites.created'))
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : t('groups.invites.createFailed')
  }
}

/** `25 Des 2026, 17.11` / `25 Dec 2026, 17:11` in the browser's local time. */
const expiry = (iso: string) => {
  const d = new Date(iso)
  const hh = String(d.getHours()).padStart(2, '0')
  const mm = String(d.getMinutes()).padStart(2, '0')
  return `${formatDate(iso)}, ${hh}${currentLocale() === 'en' ? ':' : '.'}${mm}`
}

const shareUrl = (i: Invite) =>
  `https://t.me/share/url?url=${encodeURIComponent(i.url)}&text=${encodeURIComponent(t('groups.invites.shareText'))}`

/** URL inputs per invite token (for the clipboard fallback). */
const urlInputs = new Map<string, HTMLInputElement>()
function setUrlInput(token: string, el: unknown) {
  if (el instanceof HTMLInputElement) urlInputs.set(token, el)
  else urlInputs.delete(token)
}

async function copy(i: Invite) {
  try {
    await navigator.clipboard.writeText(i.url)
    toast.success(t('groups.invites.copied'))
  } catch {
    // Clipboard blocked (insecure context / permissions): select the text for a manual copy.
    const input = urlInputs.get(i.token)
    input?.focus()
    input?.select()
    toast.show(t('groups.invites.copyManual'))
  }
}

const pendingRevoke = ref<Invite | null>(null)
async function confirmRevoke() {
  const i = pendingRevoke.value
  if (!i) return
  try {
    await revoke.mutateAsync(i.token)
    pendingRevoke.value = null
    toast.success(t('groups.invites.revoked'))
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('groups.invites.revokeFailed'))
  }
}
</script>

<template>
  <GlassCard as="section" padding="none" class="p-4 md:p-6" :aria-labelledby="headingId">
    <h3 :id="headingId" class="font-sans text-base font-semibold tracking-normal text-fg">
      {{ t('groups.invites.title') }}
    </h3>
    <p class="mt-1 text-sm leading-relaxed text-fg-muted" data-test="invite-note">
      {{ t('groups.invites.note') }}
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
        :label="t('groups.invites.labelLabel')"
        data-test="invite-label"
        :placeholder="t('groups.invites.labelPlaceholder')"
        maxlength="100"
        autocomplete="off"
      />
      <AppButton type="submit" variant="primary" :loading="create.isPending.value">
        <Link2 :size="18" :stroke-width="1.75" aria-hidden="true" />
        {{ t('groups.invites.create') }}
      </AppButton>
    </form>
    <FormAlert v-if="error" class="mt-3" :message="error" />

    <div v-if="list.isPending.value" class="mt-5 flex flex-col gap-3" aria-busy="true">
      <Skeleton v-for="i in 2" :key="i" class="h-28" rounded="inner" />
    </div>
    <p v-else-if="list.isError.value" class="mt-5 text-sm text-expense" role="alert">
      {{ list.error.value?.message ?? t('groups.invites.loadFailed') }}
    </p>
    <p v-else-if="!list.data.value?.length" class="mt-5 text-sm text-fg-subtle">
      {{ t('groups.invites.none') }}
    </p>
    <ul v-else class="mt-5 flex flex-col gap-3" :aria-label="t('groups.invites.listAria')">
      <li
        v-for="i in list.data.value"
        :key="i.token"
        data-test="invite-row"
        class="flex flex-col gap-3 rounded-inner border border-glass-border bg-glass p-4"
      >
        <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
          <p class="min-w-0 truncate text-[15px] font-semibold text-fg">
            {{ i.label ?? t('groups.invites.noLabel') }}
          </p>
          <p class="text-xs text-fg-subtle">
            {{ t('groups.invites.validUntil', { date: expiry(i.expires_at) }) }}
          </p>
        </div>
        <input
          :ref="(el) => setUrlInput(i.token, el)"
          :value="i.url"
          data-test="invite-url"
          readonly
          :aria-label="t('groups.invites.urlAria', { label: i.label ?? '' }).trim()"
          class="h-11 w-full min-w-0 truncate rounded-control border border-glass-border bg-glass-strong px-3 text-sm text-fg-muted focus:border-accent focus:outline-none"
          @focus="($event.target as HTMLInputElement).select()"
        />
        <div class="flex flex-wrap gap-2">
          <AppButton size="sm" variant="ghost" @click="copy(i)">
            <Copy :size="16" :stroke-width="1.75" aria-hidden="true" />
            {{ t('groups.invites.copy') }}
          </AppButton>
          <AppButton size="sm" variant="ghost" :href="shareUrl(i)">
            <Send :size="16" :stroke-width="1.75" aria-hidden="true" />
            {{ t('groups.invites.share') }}
          </AppButton>
          <AppButton
            size="sm"
            variant="ghost"
            class="hover:text-expense sm:ml-auto"
            aria-haspopup="dialog"
            @click="pendingRevoke = i"
          >
            <Trash2 :size="16" :stroke-width="1.75" aria-hidden="true" />
            {{ t('groups.invites.revoke') }}
          </AppButton>
        </div>
      </li>
    </ul>

    <ConfirmDialog
      :open="pendingRevoke != null"
      :title="t('groups.invites.revokeTitle')"
      :message="t('groups.invites.revokeMessage')"
      :confirm-label="t('groups.invites.revoke')"
      :loading="revoke.isPending.value"
      @confirm="confirmRevoke"
      @cancel="pendingRevoke = null"
    />
  </GlassCard>
</template>
