<script setup lang="ts">
import { useQueryClient } from '@tanstack/vue-query'
import { FileUp, LoaderCircle, TriangleAlert } from 'lucide-vue-next'
import { computed, onBeforeUnmount, ref, useId, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { api, ApiError } from '@/shared/api/client'
import type { Category, ImportRow, TxKind, Wallet } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import { useToast } from '@/shared/ui/useToast'
import { detectColumns, parseCsv, toRows, type Mapping, type RawRow } from '../import/csv'
import { toBase64 } from '../receiptImage'

const props = defineProps<{
  open: boolean
  gid: number | null | undefined
  categories: Category[]
  wallets: Wallet[]
  /** `YYYY-MM-DD`, for CSV dates printed without a year. */
  today: string
  /** AI reading is configured (PDF/screenshot). */
  scanEnabled: boolean
}>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const toast = useToast()
const qc = useQueryClient()
const inputId = useId()

type Step = 'pick' | 'map' | 'preview'
const step = ref<Step>('pick')
const busy = ref(false)
/** Seconds since the file went to the AI reader (it can take up to a minute). */
const elapsed = ref(0)
let timer: ReturnType<typeof setInterval> | undefined
function stopTimer() {
  if (timer) clearInterval(timer)
  timer = undefined
}
watch(busy, (b) => {
  stopTimer()
  elapsed.value = 0
  if (b) timer = setInterval(() => elapsed.value++, 1000)
})
onBeforeUnmount(stopTimer)
const readingStage = computed(() =>
  elapsed.value < 4
    ? t('import.stage.upload')
    : elapsed.value < 25
      ? t('import.stage.read')
      : t('import.stage.long'),
)
const error = ref<string | null>(null)
const fileName = ref('')

// CSV mapping (only shown when the columns could not be detected).
const csvRows = ref<string[][]>([])
const mapping = ref<Mapping | null>(null)

interface Row extends ImportRow {
  pick: boolean
}
const rows = ref<Row[]>([])
const walletId = ref<number | null>(null)

function reset() {
  step.value = 'pick'
  busy.value = false
  error.value = null
  fileName.value = ''
  csvRows.value = []
  mapping.value = null
  rows.value = []
  walletId.value = null
}
watch(
  () => props.open,
  (o) => o && reset(),
)

const MAX_FILE = 10 * 1024 * 1024
const year = computed(() => Number(props.today.slice(0, 4)))

async function onFile(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  error.value = null
  fileName.value = file.name
  const name = file.name.toLowerCase()
  const isCsv = name.endsWith('.csv') || name.endsWith('.txt') || file.type === 'text/csv'
  if (isCsv) {
    const text = await file.text()
    csvRows.value = parseCsv(text)
    const m = detectColumns(csvRows.value)
    if (m) {
      mapping.value = m
      await prepare(toRows(csvRows.value, m, year.value))
    } else {
      const width = Math.max(0, ...csvRows.value.slice(0, 5).map((r) => r.length))
      mapping.value = {
        header: 0,
        date: 0,
        description: Math.min(1, width - 1),
        amount: Math.min(2, width - 1),
        debit: null,
        credit: null,
        type: null,
      }
      step.value = 'map'
    }
    return
  }
  if (!props.scanEnabled) {
    error.value = t('import.csvOnly')
    return
  }
  if (file.size > MAX_FILE) {
    error.value = t('import.tooBig')
    return
  }
  const mime = file.type || (name.endsWith('.pdf') ? 'application/pdf' : '')
  busy.value = true
  try {
    const res = await api<{ rows: ImportRow[] }>('POST', `/groups/${props.gid}/import/scan`, {
      file: await toBase64(file),
      mime,
    })
    show(res.rows)
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : t('common.saveFailed')
  } finally {
    busy.value = false
  }
}

const columnOptions = computed(() => {
  const head = csvRows.value[mapping.value?.header ?? 0] ?? []
  return head.map((h, i) => ({ value: i, label: h || t('import.column', { n: i + 1 }) }))
})
async function applyMapping() {
  if (!mapping.value) return
  const parsed = toRows(csvRows.value, mapping.value, year.value)
  if (!parsed.length) {
    error.value = t('import.noRows')
    return
  }
  await prepare(parsed)
}

async function prepare(raw: RawRow[]) {
  if (!raw.length) {
    error.value = t('import.noRows')
    step.value = 'map'
    return
  }
  busy.value = true
  error.value = null
  try {
    const res = await api<{ rows: ImportRow[] }>('POST', `/groups/${props.gid}/import/prepare`, {
      rows: raw,
    })
    show(res.rows)
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : t('common.saveFailed')
  } finally {
    busy.value = false
  }
}

function show(list: ImportRow[]) {
  if (!list.length) {
    error.value = t('import.noRows')
    return
  }
  rows.value = list.map((r) => ({ ...r, pick: !r.duplicate }))
  step.value = 'preview'
}

const picked = computed(() => rows.value.filter((r) => r.pick))
const totalOut = computed(() =>
  picked.value.filter((r) => r.kind === 'expense').reduce((s, r) => s + r.amount, 0),
)
const totalIn = computed(() =>
  picked.value.filter((r) => r.kind === 'income').reduce((s, r) => s + r.amount, 0),
)
const dupes = computed(() => rows.value.filter((r) => r.duplicate).length)
const allPicked = computed(() => rows.value.length > 0 && picked.value.length === rows.value.length)
function toggleAll() {
  const v = !allPicked.value
  rows.value.forEach((r) => (r.pick = v))
}
const categoryOptions = (kind: TxKind) =>
  props.categories
    .filter((c) => c.kind === kind)
    .map((c) => ({ value: c.id, label: `${c.icon} ${c.name}` }))
const walletOptions = computed(() =>
  props.wallets.filter((w) => !w.is_default).map((w) => ({ value: w.id, label: w.name })),
)
const mainWallet = computed(() => props.wallets.find((w) => w.is_default)?.name ?? '')

async function commit() {
  if (!picked.value.length) return
  busy.value = true
  error.value = null
  try {
    const res = await api<{ created: number }>('POST', `/groups/${props.gid}/import`, {
      wallet_id: walletId.value,
      items: picked.value.map((r) => ({
        occurred_on: r.occurred_on,
        note: r.note,
        amount: r.amount,
        kind: r.kind,
        category_id: r.category_id,
      })),
    })
    const g = props.gid
    await Promise.all(
      ['transactions', 'wallets', 'overview', 'summary', 'daily', 'budgets'].map((k) =>
        qc.invalidateQueries({ queryKey: [k, g] }),
      ),
    )
    toast.success(t('import.done', { n: res.created }, res.created))
    emit('close')
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : t('common.saveFailed')
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <Modal
    :open="open"
    :title="t('import.title')"
    :description="step === 'pick' ? t('import.desc') : fileName"
    :size="step === 'preview' ? 'lg' : 'md'"
    @close="emit('close')"
  >
    <div v-if="step === 'pick'" class="flex flex-col gap-4">
      <div
        v-if="busy"
        class="flex flex-col items-center gap-3 rounded-card border border-glass-border bg-glass px-5 py-8 text-center"
        role="status"
        aria-live="polite"
        data-test="import-reading"
      >
        <LoaderCircle
          :size="32"
          :stroke-width="2"
          class="animate-spin text-accent"
          aria-hidden="true"
        />
        <div>
          <p class="font-semibold text-fg">{{ readingStage }}</p>
          <p class="mt-1 text-sm text-fg-muted tabular-nums">
            {{ t('import.elapsed', { s: elapsed }) }} · {{ t('import.keepOpen') }}
          </p>
        </div>
        <div
          class="h-1.5 w-full max-w-xs overflow-hidden rounded-full bg-glass-strong"
          aria-hidden="true"
        >
          <div class="indeterminate h-full w-1/3 rounded-full bg-accent" />
        </div>
      </div>
      <label
        v-else
        :for="inputId"
        class="flex cursor-pointer flex-col items-center gap-2 rounded-card border border-dashed border-fg/20 bg-glass px-5 py-8 text-center transition-colors hover:bg-glass-strong"
      >
        <FileUp :size="28" :stroke-width="1.5" class="text-fg-muted" aria-hidden="true" />
        <span class="font-semibold text-fg">{{ t('import.pick') }}</span>
        <span class="text-sm text-fg-muted">{{
          scanEnabled ? t('import.pickHint') : t('import.pickHintCsv')
        }}</span>
      </label>
      <input
        :id="inputId"
        type="file"
        class="sr-only"
        data-test="import-file"
        :accept="scanEnabled ? '.csv,.txt,text/csv,application/pdf,image/*' : '.csv,.txt,text/csv'"
        :disabled="busy"
        @change="onFile"
      />
      <ul class="flex flex-col gap-1 text-xs text-fg-subtle">
        <li>{{ t('import.tipCsv') }}</li>
        <li v-if="scanEnabled">{{ t('import.tipPdf') }}</li>
      </ul>
      <FormAlert v-if="error" :message="error" />
    </div>

    <div v-else-if="step === 'map' && mapping" class="flex flex-col gap-4">
      <p class="text-sm text-fg-muted">{{ t('import.mapDesc') }}</p>
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppSelect v-model="mapping.date" :label="t('import.col.date')" :options="columnOptions" />
        <AppSelect
          v-model="mapping.description"
          :label="t('import.col.description')"
          :options="columnOptions"
        />
        <AppSelect
          v-model="mapping.amount"
          :label="t('import.col.amount')"
          :placeholder="t('import.col.none')"
          :options="columnOptions"
        />
        <AppSelect
          v-model="mapping.debit"
          :label="t('import.col.debit')"
          :placeholder="t('import.col.none')"
          :options="columnOptions"
        />
        <AppSelect
          v-model="mapping.credit"
          :label="t('import.col.credit')"
          :placeholder="t('import.col.none')"
          :options="columnOptions"
        />
      </div>
      <FormAlert v-if="error" :message="error" />
    </div>

    <div v-else class="flex flex-col gap-4">
      <AppSelect
        v-model="walletId"
        :label="t('import.wallet')"
        :placeholder="mainWallet"
        :options="walletOptions"
        data-test="import-wallet"
      />
      <p v-if="dupes" class="flex items-start gap-2 text-sm text-warn">
        <TriangleAlert :size="16" :stroke-width="1.75" class="mt-0.5 shrink-0" aria-hidden="true" />
        {{ t('import.dupesNote', { n: dupes }, dupes) }}
      </p>
      <div class="flex items-center justify-between gap-3 text-sm">
        <label class="inline-flex min-h-11 cursor-pointer items-center gap-2 text-fg-muted">
          <input
            type="checkbox"
            class="size-4 accent-accent"
            :checked="allPicked"
            @change="toggleAll"
          />
          {{ t('import.selectAll') }}
        </label>
        <span class="text-right text-xs text-fg-muted tabular-nums" data-test="import-summary">
          {{ t('import.summary', { n: picked.length }, picked.length) }}
          <span class="text-expense">−{{ formatRupiah(totalOut) }}</span>
          ·
          <span class="text-income">+{{ formatRupiah(totalIn) }}</span>
        </span>
      </div>
      <ul class="-mx-1 flex max-h-[50dvh] flex-col gap-1.5 overflow-y-auto px-1">
        <li
          v-for="(r, i) in rows"
          :key="i"
          data-test="import-row"
          :class="[
            'flex flex-col gap-2 rounded-inner bg-glass p-3 sm:flex-row sm:items-center',
            !r.pick && 'opacity-55',
          ]"
        >
          <label class="flex min-w-0 flex-1 cursor-pointer items-start gap-3">
            <input v-model="r.pick" type="checkbox" class="mt-1 size-4 shrink-0 accent-accent" />
            <span class="min-w-0 flex-1">
              <span class="block text-sm break-words text-fg">{{ r.note }}</span>
              <span class="block text-xs text-fg-subtle">
                {{ formatShortDate(r.occurred_on) }}
                <span v-if="r.duplicate" class="font-semibold text-warn">
                  · {{ t('import.maybeDupe') }}</span
                >
              </span>
            </span>
            <span
              :class="[
                'shrink-0 text-sm font-semibold tabular-nums',
                r.kind === 'income' ? 'text-income' : 'text-fg',
              ]"
              >{{ r.kind === 'income' ? '+' : '−' }}{{ formatRupiah(r.amount) }}</span
            >
          </label>
          <div class="sm:w-48 sm:shrink-0">
            <AppSelect
              v-model="r.category_id"
              :aria-label="t('common.category')"
              :placeholder="t('common.noCategory')"
              :options="categoryOptions(r.kind)"
            />
          </div>
        </li>
      </ul>
      <FormAlert v-if="error" :message="error" />
    </div>

    <template #footer>
      <AppButton variant="ghost" @click="step === 'pick' ? emit('close') : reset()">
        {{ step === 'pick' ? t('common.cancel') : t('import.back') }}
      </AppButton>
      <AppButton
        v-if="step === 'map'"
        variant="primary"
        :loading="busy"
        data-test="import-apply"
        @click="applyMapping"
      >
        {{ t('import.next') }}
      </AppButton>
      <AppButton
        v-if="step === 'preview'"
        variant="primary"
        :loading="busy"
        :disabled="!picked.length"
        data-test="import-commit"
        @click="commit"
      >
        {{ t('import.commit', { n: picked.length }, picked.length) }}
      </AppButton>
    </template>
  </Modal>
</template>
