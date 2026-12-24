<script setup lang="ts">
import { Check, CloudOff, LogOut, Pencil, Plus, User, UserMinus, Users } from 'lucide-vue-next'
import { computed, nextTick, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { GroupSummary, Member } from '@/shared/api/types'
import { formatDate } from '@/shared/lib/format'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useCreateGroup, useGroups, useMembers, useRemoveMember, useRenameGroup } from '../api'
import GroupInvites from '../components/GroupInvites.vue'
import GroupNameModal from '../components/GroupNameModal.vue'

const session = useSessionStore()
const route = useRoute()
const router = useRouter()
const toast = useToast()

const list = useGroups()
const groups = computed(() => list.data.value ?? session.me?.groups ?? [])

// ---- Selection (`?group=<id>` so the detail can be deep-linked and Back works) ---------------
const queryId = computed(() => {
  const n = Number(route.query.group)
  return Number.isSafeInteger(n) && n > 0 ? n : null
})
const selected = computed<GroupSummary | null>(
  () =>
    groups.value.find((g) => g.id === queryId.value) ??
    groups.value.find((g) => g.id === session.activeGroup?.id) ??
    groups.value[0] ??
    null,
)
const selectedId = computed(() => selected.value?.id ?? null)
const isOwner = computed(() => selected.value?.role === 'owner')
const detail = ref<HTMLElement | null>(null)

async function select(g: GroupSummary) {
  if (g.id !== queryId.value) await router.push({ query: { ...route.query, group: g.id } })
  // On narrow screens the detail sits below the list.
  if (window.matchMedia?.('(max-width: 1023px)').matches) {
    await nextTick()
    detail.value?.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }
}

const roleBadge = (g: GroupSummary) =>
  g.is_personal
    ? { text: 'Pribadi', cls: 'bg-glass-strong text-fg-muted' }
    : g.role === 'owner'
      ? { text: 'Pemilik', cls: 'bg-accent/15 text-accent' }
      : { text: 'Anggota', cls: 'bg-income/15 text-income' }

// ---- Switch active group ---------------------------------------------------------------------
const switching = ref<number | null>(null)
async function switchTo(g: GroupSummary) {
  switching.value = g.id
  try {
    await session.switchGroup(g.id)
    toast.success(`Grup aktif sekarang ${g.name}.`)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Gagal mengganti grup.')
  } finally {
    switching.value = null
  }
}

// ---- Create / rename -------------------------------------------------------------------------
const create = useCreateGroup()
const rename = useRenameGroup()
const form = ref<'create' | 'rename' | null>(null)
const formError = ref<string | null>(null)

function openForm(kind: 'create' | 'rename') {
  formError.value = null
  form.value = kind
}

async function onSubmitName(name: string) {
  formError.value = null
  try {
    if (form.value === 'rename' && selected.value) {
      await rename.mutateAsync({ gid: selected.value.id, name })
      toast.success('Nama grup disimpan.')
    } else {
      const g = await create.mutateAsync(name)
      toast.success(`Grup ${g.name} dibuat.`)
      await router.push({ query: { ...route.query, group: g.id } })
    }
    form.value = null
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Gagal menyimpan grup. Coba lagi.'
  }
}

// ---- Members ---------------------------------------------------------------------------------
const members = useMembers(selectedId)
const remove = useRemoveMember(selectedId)
const sortedMembers = computed(() =>
  [...(members.data.value ?? [])].sort(
    (a, b) => Number(b.role === 'owner') - Number(a.role === 'owner'),
  ),
)
const pendingRemove = ref<Member | null>(null)
const pendingLeave = ref(false)

async function confirmRemove() {
  const m = pendingRemove.value
  if (!m) return
  try {
    await remove.mutateAsync(m.user_id)
    pendingRemove.value = null
    toast.success(`${m.display_name} dikeluarkan dari grup.`)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Gagal mengeluarkan anggota. Coba lagi.')
  }
}

async function confirmLeave() {
  const g = selected.value
  const myId = session.me?.id
  if (!g || myId == null) return
  // The backend falls back to Personal when the active group is left: show its dashboard then.
  const wasActive = g.id === session.activeGroup?.id
  try {
    await remove.mutateAsync(myId)
    pendingLeave.value = false
    toast.success(`Kamu keluar dari grup ${g.name}.`)
    if (wasActive) await router.push('/dashboard')
    else await router.replace({ query: { ...route.query, group: undefined } })
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Gagal keluar dari grup. Coba lagi.')
  }
}

// Dialogs refer to the previously selected group.
watch(selectedId, () => {
  pendingRemove.value = null
  pendingLeave.value = false
})

const initial = (name: string) => [...name.trim()][0]?.toUpperCase() ?? '?'
const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Periksa koneksi lalu coba lagi.'
</script>

<template>
  <div class="flex flex-col gap-5">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="max-w-xl text-[15px] text-fg-muted">
        Catat keuangan bersama keluarga atau teman. Semua anggota bisa melihat dan mencatat
        transaksi grup.
      </p>
      <AppButton variant="accent" aria-haspopup="dialog" @click="openForm('create')">
        <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
        Buat Grup
      </AppButton>
    </div>

    <EmptyState
      v-if="list.isError.value && !groups.length"
      title="Gagal memuat grup"
      :description="errorMessage(list.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="list.isFetching.value" @click="list.refetch()">Coba lagi</AppButton>
    </EmptyState>

    <div
      v-else
      class="grid items-start gap-5 lg:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] xl:grid-cols-[minmax(0,4fr)_minmax(0,8fr)]"
    >
      <!-- Group list -->
      <section aria-labelledby="groups-heading" class="flex flex-col gap-3">
        <h2 id="groups-heading" class="sr-only">Daftar grup</h2>
        <div v-if="list.isPending.value && !groups.length" class="flex flex-col gap-3">
          <Skeleton v-for="i in 3" :key="i" class="h-24" rounded="inner" />
        </div>
        <ul v-else class="flex flex-col gap-3">
          <li v-for="g in groups" :key="g.id">
            <GlassCard
              as="div"
              padding="none"
              data-test="group-item"
              :strong="g.id === selectedId"
              :class="[
                'relative flex flex-wrap items-center gap-x-3 gap-y-2 p-4 transition-colors',
                g.id === selectedId ? 'ring-1 ring-accent/60' : 'hover:bg-glass-strong',
              ]"
            >
              <button
                type="button"
                class="flex min-h-11 min-w-[12rem] flex-1 items-center gap-3 rounded-control text-left after:absolute after:inset-0 after:rounded-card"
                :aria-current="g.id === selectedId ? 'true' : undefined"
                :aria-label="`Lihat detail grup ${g.name}`"
                @click="select(g)"
              >
                <span
                  class="grid size-11 shrink-0 place-items-center rounded-control bg-glass-strong text-accent"
                  aria-hidden="true"
                >
                  <component :is="g.is_personal ? User : Users" :size="20" :stroke-width="1.75" />
                </span>
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-[15px] font-semibold text-fg">{{ g.name }}</span>
                  <span class="mt-0.5 flex flex-wrap items-center gap-2 text-xs text-fg-subtle">
                    <span :class="['rounded-full px-2 py-0.5 font-semibold', roleBadge(g).cls]">
                      {{ roleBadge(g).text }}
                    </span>
                    {{ g.member_count }} anggota
                  </span>
                </span>
              </button>
              <div class="relative z-10 ml-auto flex items-center">
                <span
                  v-if="g.id === session.activeGroup?.id"
                  class="inline-flex min-h-9 items-center gap-1.5 text-sm font-semibold text-accent"
                >
                  <Check :size="16" :stroke-width="2" aria-hidden="true" />
                  Grup aktif
                </span>
                <AppButton
                  v-else
                  size="sm"
                  variant="ghost"
                  :loading="switching === g.id"
                  @click="switchTo(g)"
                >
                  Pindah ke grup ini
                </AppButton>
              </div>
            </GlassCard>
          </li>
        </ul>
      </section>

      <!-- Selected group detail -->
      <section
        v-if="selected"
        ref="detail"
        class="flex scroll-mt-4 flex-col gap-5"
        aria-labelledby="group-detail-heading"
        data-test="group-detail"
      >
        <GlassCard as="div" strong padding="none" class="relative overflow-hidden p-5 md:p-6">
          <div
            class="pointer-events-none absolute -top-24 -right-16 size-64 rounded-full bg-accent/20 blur-3xl"
            aria-hidden="true"
          />
          <div class="relative flex flex-wrap items-start justify-between gap-3">
            <div class="min-w-0">
              <p class="text-sm text-fg-muted">Detail grup</p>
              <h2
                id="group-detail-heading"
                class="mt-1 text-[26px] leading-tight text-fg [overflow-wrap:anywhere]"
              >
                {{ selected.name }}
              </h2>
              <p class="mt-1 text-sm text-fg-subtle">
                {{ roleBadge(selected).text }} · {{ selected.member_count }} anggota
              </p>
            </div>
            <AppButton
              v-if="isOwner"
              size="sm"
              variant="ghost"
              aria-haspopup="dialog"
              @click="openForm('rename')"
            >
              <Pencil :size="16" :stroke-width="1.75" aria-hidden="true" />
              Ganti nama
            </AppButton>
          </div>
        </GlassCard>

        <GlassCard as="section" padding="none" class="p-4 md:p-6" aria-labelledby="members-heading">
          <h3
            id="members-heading"
            class="font-sans text-base font-semibold tracking-normal text-fg"
          >
            Anggota
          </h3>
          <div v-if="members.isPending.value" class="mt-4 flex flex-col gap-2" aria-busy="true">
            <Skeleton v-for="i in 2" :key="i" class="h-16" rounded="inner" />
          </div>
          <p v-else-if="members.isError.value" class="mt-4 text-sm text-expense" role="alert">
            {{ errorMessage(members.error.value) }}
          </p>
          <ul v-else class="mt-4 flex flex-col gap-2" aria-label="Daftar anggota">
            <li
              v-for="m in sortedMembers"
              :key="m.user_id"
              data-test="member-row"
              class="flex flex-wrap items-center gap-3 rounded-inner border border-glass-border bg-glass px-3 py-3"
            >
              <span
                class="grid size-10 shrink-0 place-items-center rounded-full bg-glass-strong font-display text-sm font-semibold text-fg"
                aria-hidden="true"
              >
                {{ initial(m.display_name) }}
              </span>
              <div class="min-w-0 flex-1">
                <p class="truncate text-[15px] font-semibold text-fg">
                  {{ m.display_name }}
                  <span v-if="m.user_id === session.me?.id" class="font-normal text-fg-subtle">
                    (kamu)
                  </span>
                </p>
                <p class="truncate text-xs text-fg-subtle">
                  {{ m.role === 'owner' ? 'Pemilik' : 'Anggota' }}
                  <template v-if="m.telegram_username"> · @{{ m.telegram_username }}</template>
                  · sejak {{ formatDate(m.joined_at) }}
                </p>
              </div>
              <AppButton
                v-if="isOwner && m.user_id !== session.me?.id"
                size="sm"
                variant="ghost"
                class="hover:text-expense"
                aria-haspopup="dialog"
                :aria-label="`Keluarkan ${m.display_name}`"
                @click="pendingRemove = m"
              >
                <UserMinus :size="16" :stroke-width="1.75" aria-hidden="true" />
                Keluarkan
              </AppButton>
            </li>
          </ul>
          <div
            v-if="!isOwner && !selected.is_personal"
            class="mt-4 flex justify-end border-t border-glass-border pt-4"
          >
            <AppButton
              variant="danger"
              size="sm"
              aria-haspopup="dialog"
              @click="pendingLeave = true"
            >
              <LogOut :size="16" :stroke-width="1.75" aria-hidden="true" />
              Keluar dari grup
            </AppButton>
          </div>
        </GlassCard>

        <GroupInvites
          v-if="isOwner && !selected.is_personal"
          :key="selected.id"
          :group-id="selected.id"
        />
        <GlassCard v-else-if="selected.is_personal" as="div" padding="none" class="p-4 md:p-6">
          <p class="text-sm leading-relaxed text-fg-muted">
            Grup Personal hanya untukmu dan tidak bisa mengundang anggota. Buat grup baru untuk
            mencatat bersama orang lain.
          </p>
        </GlassCard>
      </section>
    </div>

    <GroupNameModal
      :open="form !== null"
      :initial="form === 'rename' ? selected?.name : undefined"
      :error="formError"
      :submitting="create.isPending.value || rename.isPending.value"
      @submit="onSubmitName"
      @close="form = null"
    />

    <ConfirmDialog
      :open="pendingRemove != null"
      :title="`Keluarkan ${pendingRemove?.display_name ?? ''}?`"
      message="Dia tidak bisa lagi melihat atau mencatat transaksi di grup ini. Transaksi yang sudah dicatat tetap tersimpan."
      confirm-label="Keluarkan"
      :loading="remove.isPending.value"
      @confirm="confirmRemove"
      @cancel="pendingRemove = null"
    />

    <ConfirmDialog
      :open="pendingLeave"
      title="Keluar dari grup?"
      :message="`Kamu tidak bisa lagi melihat transaksi grup ${selected?.name ?? ''}. Untuk bergabung lagi kamu perlu link undangan baru.`"
      confirm-label="Keluar"
      :loading="remove.isPending.value"
      @confirm="confirmLeave"
      @cancel="pendingLeave = false"
    />
  </div>
</template>
