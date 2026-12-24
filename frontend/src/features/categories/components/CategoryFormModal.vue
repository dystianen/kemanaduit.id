<script setup lang="ts">
import { ref, useId, watch } from 'vue'
import type { Category, CategoryInput, TxKind } from '@/shared/api/types'
import { anyLongerThan, splitCommaList } from '@/shared/lib/list'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import KindToggle from '@/shared/ui/KindToggle.vue'
import Modal from '@/shared/ui/Modal.vue'
import { MAX_ICON_BYTES, MAX_KEYWORD_CHARS, MAX_KEYWORDS } from '../keywords'

const props = withDefaults(
  defineProps<{
    open: boolean
    initial?: Category
    /** Colour preselected for a new category (`null`: let the server pick). */
    defaultColor?: string | null
    /** Server-side error (e.g. a 422 message) shown inside the form. */
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, defaultColor: null, error: null, submitting: false },
)
const emit = defineEmits<{ submit: [input: CategoryInput]; close: [] }>()

const formId = useId()
const colorId = useId()

const kind = ref<TxKind>('expense')
const name = ref('')
const icon = ref('')
const color = ref('')
const keywords = ref('')
const nameError = ref<string | null>(null)
const iconError = ref<string | null>(null)
const keywordsError = ref<string | null>(null)

function reset() {
  const c = props.initial
  kind.value = c?.kind ?? 'expense'
  name.value = c?.name ?? ''
  icon.value = c?.icon ?? ''
  color.value = c?.color ?? props.defaultColor ?? ''
  keywords.value = c?.keywords.join(', ') ?? ''
  nameError.value = null
  iconError.value = null
  keywordsError.value = null
}

watch(
  () => props.open,
  (open) => {
    if (open) reset()
  },
  { immediate: true },
)
watch(name, () => (nameError.value = null))
watch(icon, () => (iconError.value = null))
watch(keywords, () => (keywordsError.value = null))

function onSubmit() {
  const list = splitCommaList(keywords.value)
  nameError.value = name.value.trim() ? null : 'Nama kategori wajib diisi.'
  iconError.value =
    new TextEncoder().encode(icon.value.trim()).length > MAX_ICON_BYTES
      ? 'Ikon terlalu panjang.'
      : null
  keywordsError.value =
    list.length > MAX_KEYWORDS
      ? `Maksimal ${MAX_KEYWORDS} keyword per kategori.`
      : anyLongerThan(list, MAX_KEYWORD_CHARS)
        ? `Keyword maksimal ${MAX_KEYWORD_CHARS} karakter.`
        : null
  if (nameError.value || iconError.value || keywordsError.value) return
  const input: CategoryInput = { name: name.value.trim(), kind: kind.value, keywords: list }
  // Omitted icon/colour: the server keeps the current value (or its default when creating).
  if (icon.value.trim()) input.icon = icon.value.trim()
  if (/^#[0-9a-f]{6}$/i.test(color.value)) input.color = color.value.toLowerCase()
  emit('submit', input)
}
</script>

<template>
  <Modal :open="open" :title="initial ? 'Ubah Kategori' : 'Tambah Kategori'" @close="emit('close')">
    <form
      :id="formId"
      data-test="category-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <KindToggle v-model="kind" label="Jenis kategori" />

      <AppInput
        v-model="name"
        label="Nama"
        data-test="category-name"
        placeholder="Contoh: Makanan & Minuman"
        maxlength="50"
        autocomplete="off"
        data-autofocus
        :error="nameError"
      />

      <div class="grid grid-cols-2 gap-4">
        <AppInput
          v-model="icon"
          label="Ikon"
          data-test="category-icon"
          placeholder="📦"
          maxlength="8"
          autocomplete="off"
          class="text-lg"
          hint="Satu emoji."
          :error="iconError"
        />
        <div class="flex flex-col gap-1.5">
          <label :for="colorId" class="text-sm font-medium text-fg-muted">Warna</label>
          <div
            class="relative flex h-12 items-center gap-3 rounded-control border border-glass-border bg-glass px-3 transition-colors focus-within:border-accent focus-within:bg-glass-strong hover:border-fg-subtle/50"
          >
            <span
              class="size-7 shrink-0 rounded-full border border-glass-border"
              :style="{ backgroundColor: color || undefined }"
              aria-hidden="true"
            />
            <span class="truncate text-[15px] text-fg tabular-nums uppercase">
              {{ color || 'Otomatis' }}
            </span>
            <!-- The native picker covers the whole control so any tap opens it. -->
            <input
              :id="colorId"
              v-model="color"
              type="color"
              data-test="category-color"
              class="absolute inset-0 size-full cursor-pointer opacity-0"
            />
          </div>
        </div>
      </div>

      <AppInput
        v-model="keywords"
        label="Kata Kunci"
        data-test="category-keywords"
        placeholder="kopi, makan siang"
        autocomplete="off"
        hint="Pisahkan dengan koma. Bot memakai kata ini untuk menebak kategori."
        :error="keywordsError"
      />

      <FormAlert v-if="error" :message="error" />
    </form>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">Batal</AppButton>
      <AppButton variant="primary" type="submit" :form="formId" :loading="submitting">
        Simpan
      </AppButton>
    </template>
  </Modal>
</template>
