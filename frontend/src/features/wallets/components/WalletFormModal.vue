<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Check } from 'lucide-vue-next'
import { computed, ref, useId, watch } from 'vue'
import type { Wallet, WalletInput, WalletKind } from '@/shared/api/types'
import { anyLongerThan, splitCommaList } from '@/shared/lib/list'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import { WALLET_KINDS, walletKindKey } from '../kinds'
import { MAX_ALIAS_CHARS, MAX_INITIAL_BALANCE } from '../limits'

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
const { t } = useI18n()

const formId = useId()
const defaultId = useId()

const name = ref('')
const kind = ref<WalletKind>('cash')
const aliases = ref('')
const isDefault = ref(false)
const nameError = ref<string | null>(null)
const balanceError = ref<string | null>(null)
const aliasesError = ref<string | null>(null)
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
  aliasesError.value = null
}

watch(
  () => props.open,
  (open) => {
    if (open) reset()
  },
  { immediate: true },
)
watch(name, () => (nameError.value = null))
watch(aliases, () => (aliasesError.value = null))

const kindOptions = computed(() =>
  WALLET_KINDS.map((k) => ({ value: k, label: t(walletKindKey(k)) })),
)

function onSubmit() {
  const initialBalance = balance.value() ?? 0
  nameError.value = name.value.trim() ? null : t('wallets.form.nameRequired')
  balanceError.value =
    Math.abs(initialBalance) > MAX_INITIAL_BALANCE ? t('wallets.form.balanceTooLarge') : null
  const aliasList = splitCommaList(aliases.value)
  aliasesError.value = anyLongerThan(aliasList, MAX_ALIAS_CHARS)
    ? t('wallets.form.aliasMax', { max: MAX_ALIAS_CHARS })
    : null
  if (nameError.value || balanceError.value || aliasesError.value) return
  emit('submit', {
    name: name.value.trim(),
    kind: kind.value,
    initial_balance: initialBalance,
    aliases: aliasList,
    is_default: isDefault.value,
  })
}
</script>

<template>
  <Modal
    :open="open"
    :title="initial ? t('wallets.edit') : t('wallets.add')"
    @close="emit('close')"
  >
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
          :label="t('common.name')"
          data-test="wallet-name"
          :placeholder="t('wallets.form.namePlaceholder')"
          maxlength="50"
          autocomplete="off"
          data-autofocus
          :error="nameError"
        />
        <AppSelect
          v-model="kind"
          :label="t('common.type')"
          data-test="wallet-kind"
          :options="kindOptions"
        />
      </div>

      <AppInput
        v-model="balance.model.value"
        :label="t('wallets.form.initialBalance')"
        prefix="Rp"
        data-test="wallet-balance"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="font-display text-lg font-semibold tabular-nums"
        :hint="t('wallets.form.balanceHint')"
        :error="balanceError"
        @input.capture="balance.onInput"
      />

      <AppInput
        v-model="aliases"
        :label="t('wallets.aliases')"
        data-test="wallet-aliases"
        :placeholder="t('wallets.form.aliasesPlaceholder')"
        autocomplete="off"
        autocapitalize="off"
        :hint="t('wallets.form.aliasesHint')"
        :error="aliasesError"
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
          class="grid size-6 shrink-0 place-items-center rounded-lg border border-fg-subtle text-on-accent transition-colors peer-checked:border-accent peer-checked:bg-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent"
          aria-hidden="true"
        >
          <Check v-if="isDefault" :size="16" :stroke-width="2.5" />
        </span>
        <span class="flex min-w-0 flex-col">
          <span class="text-[15px] font-medium text-fg">{{ t('wallets.form.makeDefault') }}</span>
          <span v-if="initial?.is_default" :id="`${defaultId}-hint`" class="text-sm text-fg-subtle">
            {{ t('wallets.form.defaultLocked') }}
          </span>
          <span v-else class="text-sm text-fg-subtle">
            {{ t('wallets.form.defaultHint') }}
          </span>
        </span>
      </label>

      <FormAlert v-if="error" :message="error" />
    </form>

    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton variant="primary" type="submit" :form="formId" :loading="submitting">
        {{ t('common.save') }}
      </AppButton>
    </template>
  </Modal>
</template>
