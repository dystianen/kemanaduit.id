<script setup lang="ts">
import { Plus, X } from 'lucide-vue-next'
import { computed, markRaw, ref, useId, watch, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Category, SplitInput, Wallet } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppButton from '@/shared/ui/AppButton.vue'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import FormAlert from '@/shared/ui/FormAlert.vue'
import Modal from '@/shared/ui/Modal.vue'
import SegmentedToggle from '@/shared/ui/SegmentedToggle.vue'
import { shares } from '../split'

const props = withDefaults(
  defineProps<{
    open: boolean
    categories: Category[]
    wallets: Wallet[]
    /** Other members of a shared group, offered as quick picks. */
    members?: string[]
    today: string
    error?: string | null
    submitting?: boolean
  }>(),
  { members: () => [], error: null, submitting: false },
)
const emit = defineEmits<{ submit: [input: SplitInput]; close: [] }>()
const { t } = useI18n()
const formId = useId()

const MAX = 1_000_000_000_000
const note = ref('')
const categoryId = ref<number | null>(null)
const walletId = ref<number | null>(null)
const date = ref('')
const me = ref<'in' | 'out'>('in')
const amountError = ref<string | null>(null)
const peopleError = ref<string | null>(null)
const totalValue = ref<number | null>(null)
const total = useRupiahInput({
  onChange: () => {
    amountError.value = null
    totalValue.value = total.value()
  },
})

interface Person {
  key: number
  name: string
  custom: boolean
  amount: ReturnType<typeof useRupiahInput>
  value: number | null
}
let seq = 0
// Typed as Ref<Person[]>: `amount` is markRaw, so its refs are not unwrapped.
const people = ref([]) as Ref<Person[]>
function addPerson(name = '') {
  const p: Person = {
    key: ++seq,
    name,
    custom: false,
    value: null,
    // Raw: a reactive array would unwrap the input's refs.
    amount: markRaw(
      useRupiahInput({
        onChange: () => {
          const found = people.value.find((x) => x.key === p.key)
          if (found) found.value = found.amount.value()
          peopleError.value = null
        },
      }),
    ),
  }
  people.value.push(p)
  peopleError.value = null
}
function removePerson(key: number) {
  people.value = people.value.filter((p) => p.key !== key)
}
const quickPicks = computed(() =>
  props.members.filter(
    (m) => !people.value.some((p) => p.name.trim().toLowerCase() === m.toLowerCase()),
  ),
)

function reset() {
  note.value = ''
  categoryId.value = null
  walletId.value = null
  date.value = props.today
  me.value = 'in'
  total.setValue(null)
  totalValue.value = null
  people.value = []
  addPerson()
  amountError.value = null
  peopleError.value = null
}
watch(
  () => props.open,
  (o) => o && reset(),
  { immediate: true },
)

const meOptions = computed(() => [
  { value: 'in' as const, label: t('split.meIn') },
  { value: 'out' as const, label: t('split.meOut') },
])
const categoryOptions = computed(() =>
  props.categories
    .filter((c) => c.kind === 'expense')
    .map((c) => ({ value: c.id, label: `${c.icon} ${c.name}` })),
)
const walletOptions = computed(() =>
  props.wallets.filter((w) => !w.is_default).map((w) => ({ value: w.id, label: w.name })),
)
const mainWallet = computed(() => props.wallets.find((w) => w.is_default)?.name ?? '')

const preview = computed(() =>
  shares(
    totalValue.value ?? 0,
    me.value === 'in',
    people.value.map((p) => (p.custom ? p.value : null)),
  ),
)

function onSubmit() {
  const a = total.value()
  amountError.value = a != null && a > 0 && a <= MAX ? null : t('split.amountInvalid')
  const named = people.value.filter((p) => p.name.trim())
  peopleError.value =
    named.length === 0 || named.length !== people.value.length
      ? t('split.peopleRequired')
      : !preview.value
        ? t('split.sharesInvalid')
        : null
  if (amountError.value || peopleError.value || a == null) return
  emit('submit', {
    note: note.value.trim(),
    amount: a,
    category_id: categoryId.value,
    wallet_id: walletId.value,
    occurred_on: date.value || props.today,
    include_me: me.value === 'in',
    people: people.value.map((p) => ({
      name: p.name.trim(),
      amount: p.custom ? p.value : null,
    })),
  })
}
</script>

<template>
  <Modal
    :open="open"
    :title="t('split.title')"
    :description="t('split.desc')"
    @close="emit('close')"
  >
    <form
      :id="formId"
      data-test="split-form"
      class="flex flex-col gap-4"
      novalidate
      @submit.prevent="onSubmit"
    >
      <AppInput
        v-model="note"
        :label="t('split.note')"
        data-test="split-note"
        :placeholder="t('split.notePh')"
        maxlength="200"
        autocomplete="off"
        data-autofocus
      />
      <AppInput
        v-model="total.model.value"
        :label="t('split.total')"
        prefix="Rp"
        data-test="split-amount"
        inputmode="numeric"
        autocomplete="off"
        placeholder="0"
        class="font-display text-lg font-semibold tabular-nums"
        :error="amountError"
        @input.capture="total.onInput"
      />
      <SegmentedToggle v-model="me" :label="t('split.me')" :options="meOptions" />

      <fieldset class="flex flex-col gap-2">
        <legend class="mb-1.5 text-sm font-medium text-fg-muted">{{ t('split.people') }}</legend>
        <div
          v-for="(p, i) in people"
          :key="p.key"
          class="flex flex-col gap-2 rounded-inner bg-glass p-2.5"
        >
          <div class="flex items-center gap-2">
            <div class="min-w-0 flex-1">
              <AppInput
                v-model="p.name"
                :aria-label="t('split.personAria', { n: i + 1 })"
                :data-test="`split-person-${i}`"
                :placeholder="t('split.personPh')"
                maxlength="60"
                autocomplete="off"
              />
            </div>
            <span
              v-if="preview && !p.custom"
              class="shrink-0 text-sm text-fg-muted tabular-nums"
              :data-test="`split-share-${i}`"
              >{{ formatRupiah(preview.each[i] ?? 0) }}</span
            >
            <button
              v-if="people.length > 1"
              type="button"
              class="grid size-10 shrink-0 place-items-center rounded-full text-fg-muted hover:bg-glass-strong hover:text-fg"
              :aria-label="t('split.removeAria', { name: p.name || i + 1 })"
              @click="removePerson(p.key)"
            >
              <X :size="16" :stroke-width="1.75" aria-hidden="true" />
            </button>
          </div>
          <label class="inline-flex cursor-pointer items-center gap-2 px-1 text-xs text-fg-muted">
            <input v-model="p.custom" type="checkbox" class="size-4 accent-accent" />
            {{ t('split.customShare') }}
          </label>
          <AppInput
            v-if="p.custom"
            v-model="p.amount.model.value"
            :aria-label="t('split.shareAria', { name: p.name || i + 1 })"
            prefix="Rp"
            inputmode="numeric"
            autocomplete="off"
            placeholder="0"
            class="tabular-nums"
            @input.capture="p.amount.onInput"
          />
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <button
            type="button"
            class="inline-flex h-10 items-center gap-1.5 rounded-full px-3 text-sm font-semibold text-fg-muted hover:bg-glass-strong hover:text-fg"
            data-test="split-add-person"
            @click="addPerson()"
          >
            <Plus :size="16" :stroke-width="1.75" aria-hidden="true" />
            {{ t('split.addPerson') }}
          </button>
          <button
            v-for="m in quickPicks"
            :key="m"
            type="button"
            class="h-9 rounded-full bg-glass-strong px-3 text-sm text-fg hover:bg-glass"
            @click="
              people.length === 1 && !people[0]!.name.trim() ? (people[0]!.name = m) : addPerson(m)
            "
          >
            + {{ m }}
          </button>
        </div>
        <FormAlert v-if="peopleError" :message="peopleError" />
      </fieldset>

      <p
        v-if="preview && totalValue"
        class="rounded-inner bg-accent/10 px-3 py-2.5 text-sm text-fg"
        data-test="split-preview"
      >
        {{
          t('split.preview', {
            mine: formatRupiah(preview.mine),
            owed: formatRupiah(totalValue - preview.mine),
          })
        }}
      </p>

      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <AppSelect
          v-model="categoryId"
          :label="t('common.category')"
          :placeholder="t('common.noCategory')"
          :options="categoryOptions"
        />
        <AppSelect
          v-model="walletId"
          :label="t('split.paidFrom')"
          :placeholder="mainWallet"
          :options="walletOptions"
        />
      </div>
      <AppInput v-model="date" :label="t('transactions.form.date')" type="date" />
      <FormAlert v-if="error" :message="error" />
    </form>
    <template #footer>
      <AppButton variant="ghost" @click="emit('close')">{{ t('common.cancel') }}</AppButton>
      <AppButton variant="primary" type="submit" :form="formId" :loading="submitting">
        {{ t('split.save') }}
      </AppButton>
    </template>
  </Modal>
</template>
