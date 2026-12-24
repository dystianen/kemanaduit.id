<script setup lang="ts">
import { CloudOff, Plus, Tags } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import { unusedPaletteColor } from '@/shared/lib/color'
import { ApiError } from '@/shared/api/client'
import type { Category, CategoryInput, TxKind } from '@/shared/api/types'
import AppButton from '@/shared/ui/AppButton.vue'
import ConfirmDialog from '@/shared/ui/ConfirmDialog.vue'
import EmptyState from '@/shared/ui/EmptyState.vue'
import Skeleton from '@/shared/ui/Skeleton.vue'
import { useToast } from '@/shared/ui/useToast'
import { useCategories, useCreateCategory, useDeleteCategory, useUpdateCategory } from '../api'
import CategoryCard from '../components/CategoryCard.vue'
import CategoryFormModal from '../components/CategoryFormModal.vue'

const session = useSessionStore()
const toast = useToast()
const gid = computed(() => session.activeGroup?.id)

const list = useCategories(gid)
const all = computed(() => list.data.value ?? [])
const sections = computed(() =>
  (
    [
      { kind: 'expense', title: 'Pengeluaran', empty: 'Belum ada kategori pengeluaran.' },
      { kind: 'income', title: 'Pemasukan', empty: 'Belum ada kategori pemasukan.' },
    ] as const satisfies readonly { kind: TxKind; title: string; empty: string }[]
  ).map((s) => ({ ...s, items: all.value.filter((c) => c.kind === s.kind) })),
)

// ---- Create / edit ---------------------------------------------------------------------------
const create = useCreateCategory(gid)
const update = useUpdateCategory(gid)
const formOpen = ref(false)
const editing = ref<Category | null>(null)
const formError = ref<string | null>(null)
const submitting = computed(() => create.isPending.value || update.isPending.value)
const newColor = ref<string | null>(null)

function openNew() {
  editing.value = null
  newColor.value = unusedPaletteColor(all.value.map((c) => c.color))
  formError.value = null
  formOpen.value = true
}
function openEdit(c: Category) {
  editing.value = c
  formError.value = null
  formOpen.value = true
}
function closeForm() {
  formOpen.value = false
}

async function onSubmit(input: CategoryInput) {
  formError.value = null
  try {
    if (editing.value) await update.mutateAsync({ id: editing.value.id, input })
    else await create.mutateAsync(input)
    formOpen.value = false
    toast.success('Kategori disimpan.')
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : 'Gagal menyimpan kategori. Coba lagi.'
    if (!(e instanceof ApiError && e.status === 422)) toast.error(formError.value)
  }
}

// ---- Delete ----------------------------------------------------------------------------------
const remove = useDeleteCategory(gid)
const pendingDelete = ref<Category | null>(null)
async function confirmDelete() {
  const c = pendingDelete.value
  if (!c) return
  try {
    await remove.mutateAsync(c.id)
    pendingDelete.value = null
    toast.success('Kategori dihapus.')
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : 'Gagal menghapus kategori. Coba lagi.')
  }
}

// The open form and pending delete refer to the old group's categories.
watch(gid, (now, before) => {
  if (now === before) return
  formOpen.value = false
  pendingDelete.value = null
})

const errorMessage = (e: unknown) =>
  e instanceof ApiError ? e.message : 'Periksa koneksi lalu coba lagi.'
</script>

<template>
  <div class="stagger flex flex-col gap-6">
    <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <p class="max-w-xl text-[15px] text-fg-muted">
        Kata kunci membantu bot menebak kategori dari pesanmu, mis. “kopi” → Makanan.
      </p>
      <AppButton variant="accent" aria-haspopup="dialog" @click="openNew">
        <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
        Tambah Kategori
      </AppButton>
    </div>

    <EmptyState
      v-if="list.isError.value"
      title="Gagal memuat kategori"
      :description="errorMessage(list.error.value)"
      :icon="CloudOff"
    >
      <AppButton :loading="list.isFetching.value" @click="list.refetch()">Coba lagi</AppButton>
    </EmptyState>

    <div v-else-if="list.isPending.value" class="flex flex-col gap-4" aria-busy="true">
      <Skeleton class="h-6 w-36" />
      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3">
        <Skeleton v-for="i in 6" :key="i" rounded="card" class="h-48" />
      </div>
    </div>

    <EmptyState
      v-else-if="all.length === 0"
      title="Belum ada kategori."
      description="Buat kategori agar transaksi lebih mudah dikelompokkan."
      :icon="Tags"
    >
      <AppButton variant="accent" aria-haspopup="dialog" @click="openNew">
        <Plus :size="20" :stroke-width="1.75" aria-hidden="true" />
        Tambah Kategori
      </AppButton>
    </EmptyState>

    <template v-else-if="gid != null">
      <section
        v-for="s in sections"
        :key="s.kind"
        :data-test="`section-${s.kind}`"
        :aria-labelledby="`cat-${s.kind}-title`"
        class="flex flex-col gap-4"
      >
        <div class="flex items-center gap-3">
          <span
            :class="['size-2.5 rounded-full', s.kind === 'income' ? 'bg-income' : 'bg-expense']"
            aria-hidden="true"
          />
          <h2 :id="`cat-${s.kind}-title`" class="text-xl text-fg">{{ s.title }}</h2>
          <span
            class="rounded-full bg-glass-strong px-2.5 py-0.5 text-xs font-semibold text-fg-muted tabular-nums"
          >
            {{ s.items.length }}
          </span>
        </div>
        <div v-if="s.items.length" class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3">
          <CategoryCard
            v-for="c in s.items"
            :key="c.id"
            :category="c"
            :gid="gid"
            @edit="openEdit(c)"
            @delete="pendingDelete = c"
          />
        </div>
        <p
          v-else
          class="rounded-inner border border-dashed border-glass-border px-4 py-6 text-center text-sm text-fg-subtle"
        >
          {{ s.empty }}
        </p>
      </section>
    </template>

    <CategoryFormModal
      :open="formOpen"
      :initial="editing ?? undefined"
      :default-color="newColor"
      :error="formError"
      :submitting="submitting"
      @submit="onSubmit"
      @close="closeForm"
    />

    <ConfirmDialog
      :open="pendingDelete != null"
      title="Hapus kategori?"
      message="Kategori ini akan dihapus. Transaksinya menjadi Tanpa kategori. Lanjutkan?"
      :loading="remove.isPending.value"
      @confirm="confirmDelete"
      @cancel="pendingDelete = null"
    />
  </div>
</template>
