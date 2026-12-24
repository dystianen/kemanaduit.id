<script setup lang="ts">
import { CircleAlert } from 'lucide-vue-next'
import { computed, nextTick, ref, useId, watch } from 'vue'
import { useSessionStore } from '@/features/auth/store'
import type { Category, Tx, TxKind, Wallet } from '@/shared/api/types'
import { formatRupiah, parseRupiahInput } from '@/shared/lib/format'
import { todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import Modal from '@/shared/ui/Modal.vue'
import type { TxFormPayload } from '../patch'

const props = withDefaults(
  defineProps<{
    open: boolean
    initial?: Tx
    categories: Category[]
    wallets: Wallet[]
    /** Server-side error (e.g. a 422 message) shown inside the form. */
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, error: null, submitting: false },
)
const emit = defineEmits<{ submit: [payload: TxFormPayload]; close: [] }>()

const MAX_AMOUNT = 1_000_000_000_000
const NOTE_MAX = 200

const session = useSessionStore()
const formId = useId()

const kind = ref<TxKind>('expense')
const amountText = ref('')
const categoryId = ref<number | null>(null)
const walletId = ref<number | null>(null)
const date = ref('')
const note = ref('')
const amountError = ref<string | null>(null)
const dateError = ref<string | null>(null)
const walletError = ref<string | null>(null)

const today = () => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta'))
const defaultWallet = () =>
  (props.wallets.find((w) => w.is_default) ?? props.wallets[0])?.id ?? null
/** `"25000"` → `"25.000"` (thousand separators, no "Rp"). */
const groupDigits = (digits: string) => (digits ? formatRupiah(Number(digits)).slice(2) : '')

function reset() {
  const tx = props.initial
  kind.value = tx?.kind ?? 'expense'
  amountText.value = tx ? groupDigits(String(tx.amount)) : ''
  categoryId.value = tx?.category?.id ?? null
  walletId.value = tx?.wallet.id ?? defaultWallet()
  date.value = tx?.occurred_on ?? today()
  note.value = tx?.note ?? ''
  amountError.value = null
  dateError.value = null
  walletError.value = null
}

watch(
  () => props.open,
  (open) => {
    if (open) reset()
  },
  { immediate: true },
)
// Wallets may arrive after the modal opened (first load).
watch(
  () => props.wallets,
  () => {
    if (props.open && walletId.value == null) walletId.value = defaultWallet()
  },
)
watch(walletId, (id) => {
  if (id != null) walletError.value = null
})

const categoryOptions = computed(() =>
  props.categories
    .filter((c) => c.kind === kind.value)
    .map((c) => ({ value: c.id, label: `${c.icon} ${c.name}` })),
)
const walletOptions = computed(() => props.wallets.map((w) => ({ value: w.id, label: w.name })))

function setKind(k: TxKind) {
  if (k === kind.value) return
  kind.value = k
  // Categories are per kind: the old selection cannot belong to the new list.
  categoryId.value = null
}

/** Keeps only digits (max 15, still a safe integer) and re-inserts the separators. */
const amountModel = computed({
  get: () => amountText.value,
  set: (v: string | number | null) => {
    const digits = String(v ?? '')
      .replace(/\D/g, '')
      .replace(/^0+(?=\d)/, '')
      .slice(0, 15)
    amountText.value = groupDigits(digits)
    amountError.value = null
  },
})

/** After re-formatting, keep the caret behind the same number of digits. */
function onAmountInput(e: Event) {
  const el = e.target as HTMLInputElement
  const digitsBefore = el.value
    .slice(0, el.selectionStart ?? el.value.length)
    .replace(/\D/g, '').length
  void nextTick(() => {
    if (el.value !== amountText.value) el.value = amountText.value
    if (document.activeElement !== el) return
    let pos = 0
    for (let seen = 0; pos < el.value.length && seen < digitsBefore; pos++) {
      if (/\d/.test(el.value[pos])) seen++
    }
    el.setSelectionRange(pos, pos)
  })
}

function onSubmit() {
  const amount = parseRupiahInput(amountText.value) ?? 0
  amountError.value =
    amount <= 0
      ? 'Jumlah harus lebih dari 0.'
      : amount > MAX_AMOUNT
        ? 'Jumlah maksimal Rp1.000.000.000.000.'
        : null
  dateError.value = /^\d{4}-\d{2}-\d{2}$/.test(date.value) ? null : 'Tanggal wajib diisi.'
  walletError.value = walletId.value == null ? 'Pilih kantong.' : null
  if (amountError.value || dateError.value || walletId.value == null) return
  emit('submit', {
    kind: kind.value,
    amount,
    category_id: categoryId.value,
    wallet_id: walletId.value,
    note: note.value.trim(),
    occurred_on: date.value,
  })
}

const kinds: { value: TxKind; label: string }[] = [
  { value: 'expense', label: 'Pengeluaran' },
  { value: 'income', label: 'Pemasukan' },
]
</script>

<template>
  <Modal
    :open="open"
    :title="initial ? 'Ubah Transaksi' : 'Tambah Transaksi'"
    @close="emit('close')"
  >
    <form
      :id="formId"
      data-test="tx-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <div class="glass flex rounded-full p-1" role="group" aria-label="Jenis transaksi">
        <button
          v-for="k in kinds"
          :key="k.value"
          type="button"
          :data-test="`kind-${k.value}`"
          :aria-pressed="kind === k.value"
          :class="[
            'h-11 flex-1 rounded-full px-4 text-sm font-semibold transition-colors',
            kind === k.value
              ? k.value === 'income'
                ? 'bg-income text-bg'
                : 'bg-expense text-bg'
              : 'text-fg-muted hover:text-fg',
          ]"
          @click="setKind(k.value)"
        >
          {{ k.label }}
        </button>
      </div>

      <AppInput
        v-model="amountModel"
        label="Jumlah"
        prefix="Rp"
        data-test="tx-amount"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        data-autofocus
        class="font-display text-lg font-semibold tabular-nums"
        :error="amountError"
        @input="onAmountInput"
      />

      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <AppSelect
          v-model="categoryId"
          label="Kategori"
          data-test="tx-category"
          placeholder="Tanpa kategori"
          :options="categoryOptions"
        />
        <AppSelect
          v-model="walletId"
          label="Kantong"
          data-test="tx-wallet"
          :options="walletOptions"
          :error="walletError"
        />
      </div>

      <AppInput
        v-model="date"
        label="Tanggal"
        type="date"
        data-test="tx-date"
        required
        :error="dateError"
      />

      <AppInput
        v-model="note"
        label="Catatan"
        data-test="tx-note"
        placeholder="mis. kopi susu"
        :maxlength="NOTE_MAX"
        autocomplete="off"
      />

      <p
        v-if="error"
        role="alert"
        class="flex items-start gap-2 rounded-control border border-expense/40 bg-expense/10 px-4 py-3 text-sm text-expense"
      >
        <CircleAlert class="mt-0.5 shrink-0" :size="18" :stroke-width="1.75" aria-hidden="true" />
        <span>{{ error }}</span>
      </p>
    </form>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">Batal</AppButton>
      <AppButton
        variant="accent"
        type="submit"
        :form="formId"
        :loading="submitting"
        :disabled="wallets.length === 0"
      >
        Simpan
      </AppButton>
    </template>
  </Modal>
</template>
