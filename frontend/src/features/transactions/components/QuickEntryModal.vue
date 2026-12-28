<script setup lang="ts">
import { ChevronDown, SquarePen } from 'lucide-vue-next'
import { computed, reactive, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { ApiError } from '@/shared/api/client'
import type { Category, QuickParse, ReceiptScan, TxKind, Wallet } from '@/shared/api/types'
import { formatRupiahExact } from '@/shared/lib/format'
import { addDays, todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import { useToast } from '@/shared/ui/useToast'
import { parseQuick, useAddKeyword, useCreateTransaction } from '../api'
import type { TxFormPayload } from '../patch'
import ReceiptScanButton from './ReceiptScanButton.vue'

/*
 * Quick entry: type transactions the way you'd send them to the Telegram bot ("kopi 18rb,
 * parkir 2k", "+gaji 8jt", "bensin 50rb pake bca"). The server's bot parser reads the text as
 * you type; Enter saves everything it found. An item without a category asks for one, and
 * the word that should have matched can be remembered for next time, as in the bot.
 */
const props = defineProps<{
  open: boolean
  gid: number | null | undefined
  categories: Category[]
  wallets: Wallet[]
  /** Offer the receipt scanner (server has it configured). */
  scan: boolean
}>()
const emit = defineEmits<{ close: []; full: [draft: Partial<TxFormPayload> | null] }>()

const { t } = useI18n()
const session = useSessionStore()
const toast = useToast()
const create = useCreateTransaction(() => props.gid)
const addKeyword = useAddKeyword(() => props.gid)

const EXAMPLES = ['kopi 18rb', 'makan 25rb, parkir 2k', '+gaji 8jt', 'bensin 50rb pake bca']

const text = ref('')
const result = ref<QuickParse | null>(null)
/** The text `result` was read from; differs while a parse is pending. */
const parsedText = ref('')
const parseError = ref<string | null>(null)
const saveError = ref<string | null>(null)
const saving = ref(false)
/** Items already saved from this exact text (a save that failed midway); a retry skips them. */
const savedUpTo = ref(0)
/** Per item (by index): the category the user picked, and whether to remember its word. */
const picked = reactive<Record<number, number | null>>({})
const remember = reactive<Record<number, boolean>>({})

const today = () => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'))
const date = ref(today())

watch(
  () => props.open,
  (open) => {
    if (!open) return
    text.value = ''
    result.value = null
    parsedText.value = ''
    parseError.value = null
    saveError.value = null
    savedUpTo.value = 0
    date.value = today()
    clearPicks()
  },
)

function clearPicks() {
  for (const k of Object.keys(picked)) delete picked[+k]
  for (const k of Object.keys(remember)) delete remember[+k]
}

let timer: ReturnType<typeof setTimeout> | undefined
let seq = 0
/** Reads `text` now; resolves once the newest parse has landed. */
async function parseNow(): Promise<void> {
  clearTimeout(timer)
  const value = text.value
  if (value === parsedText.value) return
  const id = ++seq
  if (!value.trim() || props.gid == null) {
    result.value = null
    parsedText.value = value
    clearPicks()
    return
  }
  try {
    const r = await parseQuick(props.gid, value)
    if (id !== seq) return
    // Items are matched by position: a changed text can shift them, so picks start over
    // unless the number of items stayed the same (typing a note, fixing an amount).
    if (r.items.length !== (result.value?.items.length ?? -1)) clearPicks()
    result.value = r
    parsedText.value = value
    parseError.value = null
  } catch (e) {
    if (id !== seq) return
    parseError.value = e instanceof ApiError ? e.message : t('transactions.quick.parseFailed')
  }
}
watch(text, () => {
  savedUpTo.value = 0
  clearTimeout(timer)
  timer = setTimeout(() => void parseNow(), 250)
})

const byId = computed(() => new Map(props.categories.map((c) => [c.id, c])))
const defaultWallet = computed(() => props.wallets.find((w) => w.is_default) ?? props.wallets[0])
const walletName = (id: number | null) =>
  (id == null ? defaultWallet.value : props.wallets.find((w) => w.id === id))?.name ?? ''

interface Row {
  kind: TxKind
  amount: number
  note: string
  category: Category | null
  walletId: number | null
  /** Word to remember, when the user picked the category themselves. */
  keyword: string | null
  needsPick: boolean
}
const rows = computed<Row[]>(() =>
  (result.value?.items ?? []).map((it, i) => {
    const pick = picked[i]
    const category =
      pick != null
        ? (byId.value.get(pick) ?? null)
        : it.category_id != null
          ? (byId.value.get(it.category_id) ?? null)
          : null
    return {
      // A picked category decides the kind, as in the bot's picker.
      kind: category?.kind ?? it.kind,
      amount: it.amount,
      note: it.note,
      category,
      walletId: it.wallet_id,
      keyword: it.category_id == null && pick != null ? it.keyword : null,
      needsPick: it.category_id == null,
    }
  }),
)
const missing = computed(() => rows.value.filter((r) => r.category == null).length)
const pending = computed(() => text.value !== parsedText.value)
const canSave = computed(
  () =>
    rows.value.length > 0 &&
    missing.value === 0 &&
    !pending.value &&
    !saving.value &&
    props.wallets.length > 0,
)

/** Expense categories first, then income; picking one sets the item's kind. */
const categoryOptions = computed(() => {
  const list = [...props.categories].sort((a, b) =>
    a.kind === b.kind ? 0 : a.kind === 'expense' ? -1 : 1,
  )
  return list.map((c) => ({ value: c.id, label: `${c.icon} ${c.name}` }))
})

function pick(i: number, value: string) {
  picked[i] = value === '' ? null : Number(value)
  remember[i] ??= true
}

async function save() {
  await parseNow()
  if (!canSave.value) return
  saving.value = true
  saveError.value = null
  const list = rows.value
  let done = savedUpTo.value
  try {
    for (const r of list.slice(done)) {
      await create.mutateAsync({
        kind: r.kind,
        amount: r.amount,
        category_id: r.category!.id,
        wallet_id: r.walletId,
        note: r.note,
        occurred_on: date.value,
      })
      done++
      savedUpTo.value = done
    }
    // Remembering a word is a bonus: a failure there must not undo the save.
    await Promise.allSettled(
      list.flatMap((r, i) =>
        r.keyword && remember[i] !== false
          ? [addKeyword.mutateAsync({ categoryId: r.category!.id, keyword: r.keyword })]
          : [],
      ),
    )
    toast.success(
      list.length === 1 ? t('transactions.saved') : t('transactions.quick.savedMany', { n: done }),
    )
    emit('close')
  } catch (e) {
    const msg = e instanceof ApiError ? e.message : t('transactions.saveFailed')
    // Saved ones stay saved; a retry continues from the first unsaved item.
    saveError.value =
      done > 0 ? t('transactions.quick.partlySaved', { done, total: list.length, msg }) : msg
  } finally {
    saving.value = false
  }
}

function onKeydown(e: KeyboardEvent) {
  if (e.key !== 'Enter' || e.shiftKey || e.isComposing) return
  e.preventDefault()
  void save()
}

function useExample(ex: string) {
  text.value = ex
  void parseNow()
}

/** The full form, prefilled with the first item (or empty). */
function openFull() {
  const r = rows.value[0]
  emit(
    'full',
    r
      ? {
          kind: r.kind,
          amount: r.amount,
          note: r.note,
          category_id: r.category?.id ?? null,
          wallet_id: r.walletId ?? undefined,
          occurred_on: date.value,
        }
      : { occurred_on: date.value },
  )
}

function onScanned(s: ReceiptScan) {
  const d = s.draft
  if (!d) return
  emit('full', {
    kind: 'expense',
    amount: d.amount,
    note: d.note,
    occurred_on: d.occurred_on,
    category_id: d.category_id,
  })
}

const yesterday = computed(() => addDays(today(), -1))
</script>

<template>
  <Modal :open="open" :title="t('transactions.quick.title')" @close="emit('close')">
    <div class="flex flex-col gap-4">
      <div>
        <label for="quick-entry" class="sr-only">{{ t('transactions.quick.title') }}</label>
        <textarea
          id="quick-entry"
          v-model="text"
          data-test="quick-text"
          data-autofocus
          rows="2"
          maxlength="2000"
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          enterkeyhint="done"
          :placeholder="t('transactions.quick.placeholder')"
          class="block min-h-14 w-full resize-none rounded-control border border-glass-border bg-glass px-4 py-3.5 text-[17px] leading-snug text-fg [field-sizing:content] placeholder:text-fg-subtle hover:border-fg-subtle/50 focus:border-accent focus:bg-glass-strong focus:outline-none"
          @keydown="onKeydown"
        />
        <p class="mt-2 text-sm text-fg-subtle">{{ t('transactions.quick.hint') }}</p>
      </div>

      <!-- Nothing typed yet: tappable examples. -->
      <div v-if="!text.trim()" class="flex flex-wrap gap-2" data-test="quick-examples">
        <button
          v-for="ex in EXAMPLES"
          :key="ex"
          type="button"
          class="rounded-full border border-glass-border bg-glass px-3.5 py-1.5 text-sm text-fg-muted transition-colors hover:border-fg-subtle/50 hover:text-fg"
          @click="useExample(ex)"
        >
          {{ ex }}
        </button>
      </div>

      <!-- What the parser read. -->
      <ul
        v-if="rows.length"
        class="flex flex-col gap-2"
        data-test="quick-preview"
        aria-live="polite"
      >
        <li
          v-for="(r, i) in rows"
          :key="i"
          class="rounded-inner border border-glass-border bg-glass px-4 py-3"
          :class="{ 'opacity-60': pending }"
        >
          <div class="flex items-baseline justify-between gap-3">
            <span class="min-w-0 truncate font-medium text-fg">
              {{ r.note || r.category?.name || '—' }}
            </span>
            <span
              :class="[
                'shrink-0 font-display font-semibold tabular-nums',
                r.kind === 'income' ? 'text-income' : 'text-fg',
              ]"
            >
              {{ r.kind === 'income' ? '+' : '−' }}{{ formatRupiahExact(r.amount) }}
            </span>
          </div>
          <div class="mt-2 flex flex-wrap items-center gap-2 text-sm">
            <span class="relative inline-flex">
              <select
                :value="r.category?.id ?? ''"
                :aria-label="t('common.category')"
                :data-test="`quick-category-${i}`"
                :class="[
                  'h-8 appearance-none rounded-full border py-0 pr-8 pl-3 text-sm transition-colors focus:outline-none',
                  r.category
                    ? 'border-glass-border bg-glass-strong text-fg'
                    : 'border-warn/60 bg-warn/10 text-warn',
                ]"
                @change="pick(i, ($event.target as HTMLSelectElement).value)"
              >
                <option v-if="!r.category" value="">
                  {{ t('transactions.quick.pickCategory') }}
                </option>
                <option v-for="o in categoryOptions" :key="o.value" :value="o.value">
                  {{ o.label }}
                </option>
              </select>
              <ChevronDown
                class="pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2 opacity-70"
                :size="14"
                aria-hidden="true"
              />
            </span>
            <span class="text-fg-subtle">· {{ walletName(r.walletId) }}</span>
          </div>
          <label
            v-if="r.keyword"
            class="mt-2 flex cursor-pointer items-center gap-2 text-sm text-fg-muted"
          >
            <input
              type="checkbox"
              class="size-4 accent-[var(--color-accent)]"
              :checked="remember[i] !== false"
              @change="remember[i] = ($event.target as HTMLInputElement).checked"
            />
            {{ t('transactions.quick.remember', { word: r.keyword, category: r.category?.name }) }}
          </label>
        </li>
      </ul>

      <p
        v-else-if="text.trim() && !pending && result"
        class="rounded-inner bg-glass px-4 py-3 text-sm text-fg-muted"
        role="status"
      >
        {{ t('transactions.quick.noAmount') }}
      </p>

      <p v-if="result?.skipped.length && rows.length" class="text-sm text-fg-subtle">
        {{ t('transactions.quick.skipped', { list: result.skipped.join(', ') }) }}
      </p>

      <!-- Date: today by default, like a chat message. -->
      <div
        class="flex flex-wrap items-center gap-2"
        role="group"
        :aria-label="t('transactions.form.date')"
      >
        <button
          v-for="d in [
            { iso: today(), label: t('transactions.quick.today') },
            { iso: yesterday, label: t('transactions.quick.yesterday') },
          ]"
          :key="d.iso"
          type="button"
          :aria-pressed="date === d.iso"
          :class="[
            'h-8 rounded-full px-3.5 text-sm font-medium transition-colors',
            date === d.iso ? 'bg-fg text-on-accent' : 'bg-glass text-fg-muted hover:text-fg',
          ]"
          @click="date = d.iso"
        >
          {{ d.label }}
        </button>
        <input
          v-model="date"
          type="date"
          :max="today()"
          :aria-label="t('transactions.form.date')"
          class="h-8 rounded-full border border-glass-border bg-glass px-3 text-sm text-fg focus:border-accent focus:outline-none"
        />
      </div>

      <p v-if="missing && !pending" class="text-sm text-warn" data-test="quick-missing">
        {{ t('transactions.quick.needCategory', { n: missing }) }}
      </p>

      <FormAlert v-if="parseError || saveError" :message="(saveError ?? parseError)!" />

      <ReceiptScanButton v-if="scan" @scanned="onScanned" />

      <div class="border-t border-glass-border pt-4">
        <button
          type="button"
          data-test="quick-full"
          class="inline-flex items-center gap-1.5 text-sm font-medium text-fg-muted underline-offset-4 hover:text-fg hover:underline"
          @click="openFull"
        >
          <SquarePen :size="16" aria-hidden="true" />
          {{ t('transactions.quick.full') }}
        </button>
      </div>
    </div>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton
        variant="primary"
        data-test="quick-save"
        :loading="saving"
        :disabled="!canSave"
        @click="save"
      >
        {{
          rows.length > 1 ? t('transactions.quick.saveMany', { n: rows.length }) : t('common.save')
        }}
      </AppButton>
    </template>
  </Modal>
</template>
