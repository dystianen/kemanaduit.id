<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Pencil, Plus, Trash2, X } from 'lucide-vue-next'
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue'
import { withAlpha } from '@/shared/lib/color'
import { ApiError } from '@/shared/api/client'
import type { Category } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { splitCommaList } from '@/shared/lib/list'
import AppInput from '@/shared/ui/AppInput.vue'
import GlassCard from '@/shared/ui/GlassCard.vue'
import { useToast } from '@/shared/ui/useToast'
import { useUpdateCategory } from '../api'

const props = defineProps<{ category: Category; gid: number }>()
const emit = defineEmits<{ edit: []; delete: [] }>()

const toast = useToast()
const { t } = useI18n()
const update = useUpdateCategory(() => props.gid)
const pending = computed(() => update.isPending.value)

const draft = ref('')
const error = ref<string | null>(null)
watch(draft, () => (error.value = null))

const tint = computed(() => ({
  backgroundColor: withAlpha(props.category.color, 0.16),
  boxShadow: `inset 0 0 0 1px ${withAlpha(props.category.color, 0.45)}`,
}))

/** Keyword edits send the full category (PATCH takes the whole input). */
async function saveKeywords(keywords: string[]): Promise<boolean> {
  const c = props.category
  error.value = null
  try {
    await update.mutateAsync({
      id: c.id,
      input: { name: c.name, kind: c.kind, icon: c.icon, color: c.color, keywords },
    })
    return true
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : t('categories.card.saveFailed')
    if (!(e instanceof ApiError && e.status === 422)) toast.error(error.value)
    return false
  }
}

const field = useTemplateRef<HTMLElement>('field')
const inputEl = () => field.value?.querySelector('input') ?? null

async function add() {
  if (pending.value) return
  const fresh = splitCommaList(draft.value).filter((k) => !props.category.keywords.includes(k))
  if (fresh.length === 0) {
    draft.value = ''
    return
  }
  // The input is disabled while saving, which drops focus: give it back afterwards.
  const refocus = document.activeElement === inputEl()
  if (await saveKeywords([...props.category.keywords, ...fresh])) draft.value = ''
  if (refocus) void nextTick(() => inputEl()?.focus())
}

function onEnter(e: KeyboardEvent) {
  if (e.isComposing) return
  e.preventDefault()
  void add()
}

/** The removed chip's × button (and the disabled input) lose focus: land on the input. */
async function remove(keyword: string) {
  if (pending.value) return
  await saveKeywords(props.category.keywords.filter((k) => k !== keyword))
  void nextTick(() => inputEl()?.focus())
}
</script>

<template>
  <GlassCard as="article" padding="sm" data-test="category-card" class="flex flex-col gap-4 p-4">
    <div class="flex items-center gap-3">
      <span
        class="grid size-12 shrink-0 place-items-center rounded-control text-2xl leading-none"
        :style="tint"
        aria-hidden="true"
      >
        {{ category.icon }}
      </span>
      <div class="min-w-0 flex-1">
        <h3 class="truncate font-sans text-base font-semibold tracking-normal text-fg">
          {{ category.name }}
        </h3>
        <p class="text-xs text-fg-subtle tabular-nums">
          {{ t('categories.card.keywordCount', category.keywords.length) }}
          <template v-if="category.monthly_budget">
            · {{ t('categories.card.budget', { amount: formatRupiah(category.monthly_budget) }) }}
          </template>
        </p>
      </div>
      <div class="-mr-1.5 flex shrink-0">
        <button
          type="button"
          class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-glass-strong hover:text-fg"
          :aria-label="t('categories.card.editAria', { name: category.name })"
          aria-haspopup="dialog"
          @click="emit('edit')"
        >
          <Pencil :size="18" :stroke-width="1.75" aria-hidden="true" />
        </button>
        <button
          type="button"
          class="grid size-11 place-items-center rounded-full text-fg-muted transition-colors hover:bg-expense/15 hover:text-expense"
          :aria-label="t('categories.card.deleteAria', { name: category.name })"
          aria-haspopup="dialog"
          @click="emit('delete')"
        >
          <Trash2 :size="18" :stroke-width="1.75" aria-hidden="true" />
        </button>
      </div>
    </div>

    <ul
      v-if="category.keywords.length"
      class="flex flex-wrap gap-2"
      :aria-label="t('categories.card.keywordsAria', { name: category.name })"
      :class="pending && 'opacity-60'"
    >
      <li
        v-for="k in category.keywords"
        :key="k"
        class="inline-flex h-8 max-w-full items-center gap-0.5 rounded-full border border-glass-border bg-glass-strong pr-1 pl-3 text-sm text-fg"
      >
        <span class="truncate">{{ k }}</span>
        <!-- 24 px visual, 44 px hit area through the ::after overlay. -->
        <button
          type="button"
          class="relative grid size-6 shrink-0 place-items-center rounded-full text-fg-subtle transition-colors after:absolute after:-inset-2.5 after:content-[''] hover:bg-glass-strong hover:text-fg disabled:pointer-events-none"
          :aria-label="t('categories.card.removeKeyword', { keyword: k })"
          :disabled="pending"
          @click="remove(k)"
        >
          <X :size="14" :stroke-width="2" aria-hidden="true" />
        </button>
      </li>
    </ul>
    <p v-else class="text-sm text-fg-subtle">{{ t('categories.card.noKeywords') }}</p>

    <div ref="field">
      <AppInput
        v-model="draft"
        data-test="keyword-input"
        :placeholder="t('categories.card.addPlaceholder')"
        :aria-label="t('categories.card.addAria', { name: category.name })"
        autocomplete="off"
        autocapitalize="off"
        enterkeyhint="done"
        :disabled="pending"
        :error="error"
        @keydown.enter="onEnter"
      >
        <template #suffix>
          <button
            type="button"
            class="-mr-3 grid size-11 shrink-0 place-items-center rounded-full text-fg-muted transition-colors hover:text-accent disabled:opacity-40"
            :aria-label="t('categories.card.saveAria', { name: category.name })"
            :disabled="pending || !draft.trim()"
            @click="add"
          >
            <Plus :size="18" :stroke-width="1.75" aria-hidden="true" />
          </button>
        </template>
      </AppInput>
    </div>
  </GlassCard>
</template>
