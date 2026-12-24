<script setup lang="ts">
import { Check } from 'lucide-vue-next'
import { ref, useId, watch } from 'vue'
import type { Wallet, WalletInput, WalletKind } from '@/shared/api/types'
import { splitCommaList } from '@/shared/lib/list'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import { walletKinds } from '../kinds'

const props = withDefaults(
  defineProps<{
    open: boolean
    initial?: Wallet
    /** Server-side error (e.g. a 422 message) shown inside the form. */
    error?: string | null
    submitting?: boolean
  }>(),
  { initial: undefined, error: null, submitting: false },
)
const emit = defineEmits<{ submit: [input: WalletInput]; close: [] }>()

const MAX_BALANCE = 1_000_000_000_000

const formId = useId()
const defaultId = useId()

const name = ref('')
const kind = ref<WalletKind>('cash')
const aliases = ref('')
const isDefault = ref(false)
const nameError = ref<string | null>(null)
const balanceError = ref<string | null>(null)
const balance = useRupiahInput({ allowNegative: true, onChange: () => (balanceError.value = null) })

function reset() {
  const w = props.initial
  name.value = w?.name ?? ''
  kind.value = w?.kind ?? 'cash'
  balance.setValue(w ? w.initial_balance : null)
  aliases.value = w?.aliases.join(', ') ?? ''
  isDefault.value = w?.is_default ?? false
  nameError.value = null
  balanceError.value = null
}

watch(
  () => props.open,
  (open) => {
    if (open) reset()
  },
  { immediate: true },
)
watch(name, () => (nameError.value = null))

const kindOptions = (Object.keys(walletKinds) as WalletKind[]).map((k) => ({
  value: k,
  label: walletKinds[k],
}))

function onSubmit() {
  const initialBalance = balance.value() ?? 0
  nameError.value = name.value.trim() ? null : 'Nama kantong wajib diisi.'
  balanceError.value =
    Math.abs(initialBalance) > MAX_BALANCE ? 'Saldo maksimal Rp1.000.000.000.000.' : null
  if (nameError.value || balanceError.value) return
  emit('submit', {
    name: name.value.trim(),
    kind: kind.value,
    initial_balance: initialBalance,
    aliases: splitCommaList(aliases.value),
    is_default: isDefault.value,
  })
}
</script>

<template>
  <Modal :open="open" :title="initial ? 'Ubah Kantong' : 'Tambah Kantong'" @close="emit('close')">
    <form
      :id="formId"
      data-test="wallet-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <div class="grid grid-cols-1 gap-4 sm:grid-cols-[minmax(0,1fr)_11rem]">
        <AppInput
          v-model="name"
          label="Nama"
          data-test="wallet-name"
          placeholder="Contoh: BCA, GoPay, Tunai"
          maxlength="50"
          autocomplete="off"
          data-autofocus
          :error="nameError"
        />
        <AppSelect v-model="kind" label="Tipe" data-test="wallet-kind" :options="kindOptions" />
      </div>

      <AppInput
        v-model="balance.model.value"
        label="Saldo Awal"
        prefix="Rp"
        data-test="wallet-balance"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="font-display text-lg font-semibold tabular-nums"
        hint="Saldo sebelum transaksi tercatat."
        :error="balanceError"
        @input="balance.onInput"
      />

      <AppInput
        v-model="aliases"
        label="Alias untuk bot"
        data-test="wallet-aliases"
        placeholder="bca, m-banking"
        autocomplete="off"
        autocapitalize="off"
        hint="Kata yang kamu ketik di chat, mis. bca, m-banking"
      />

      <label
        :for="defaultId"
        :class="[
          'group flex min-h-14 items-center gap-3 rounded-control border border-glass-border bg-glass px-4 py-3 transition-colors has-[:focus-visible]:border-accent',
          initial?.is_default ? 'cursor-default' : 'cursor-pointer hover:bg-glass-strong',
        ]"
      >
        <input
          :id="defaultId"
          v-model="isDefault"
          type="checkbox"
          data-test="wallet-default"
          class="peer sr-only"
          :disabled="initial?.is_default"
          :aria-describedby="initial?.is_default ? `${defaultId}-hint` : undefined"
        />
        <span
          class="grid size-6 shrink-0 place-items-center rounded-lg border border-fg-subtle text-bg transition-colors peer-checked:border-accent peer-checked:bg-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent"
          aria-hidden="true"
        >
          <Check v-if="isDefault" :size="16" :stroke-width="2.5" />
        </span>
        <span class="flex min-w-0 flex-col">
          <span class="text-[15px] font-medium text-fg">Jadikan kantong utama</span>
          <span v-if="initial?.is_default" :id="`${defaultId}-hint`" class="text-sm text-fg-subtle">
            Pilih kantong lain sebagai utama untuk menggantinya.
          </span>
          <span v-else class="text-sm text-fg-subtle">
            Dipakai bot kalau pesan tidak menyebut kantong.
          </span>
        </span>
      </label>

      <FormAlert v-if="error" :message="error" />
    </form>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">Batal</AppButton>
      <AppButton variant="accent" type="submit" :form="formId" :loading="submitting">
        Simpan
      </AppButton>
    </template>
  </Modal>
</template>
