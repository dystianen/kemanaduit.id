<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { computed } from 'vue'
import type { Category, Member, TxKind, Wallet } from '@/shared/api/types'
import AppInput from '@/shared/ui/AppInput.vue'
import AppSelect from '@/shared/ui/AppSelect.vue'
import type { TxFilters } from '../filters'

const props = defineProps<{
  categories: Category[]
  wallets: Wallet[]
  /** Empty in a personal group: the member filter is hidden. */
  members: Member[]
}>()
const model = defineModel<TxFilters>({ required: true })
const { t } = useI18n()

const kindOptions = computed<{ value: TxKind; label: string }[]>(() => [
  { value: 'expense', label: t('common.expense') },
  { value: 'income', label: t('common.income') },
])
const categoryOptions = computed(() =>
  props.categories
    .filter((c) => !model.value.kind || c.kind === model.value.kind)
    .map((c) => ({ value: c.id, label: `${c.icon} ${c.name}` })),
)
const walletOptions = computed(() => props.wallets.map((w) => ({ value: w.id, label: w.name })))
const memberOptions = computed(() =>
  props.members.map((m) => ({ value: m.user_id, label: m.display_name })),
)

function set<K extends keyof TxFilters>(key: K, value: TxFilters[K]) {
  const next = { ...model.value, [key]: value }
  // A category of the other kind would match nothing.
  if (key === 'kind' && value && next.category_id != null) {
    const cat = props.categories.find((c) => c.id === next.category_id)
    if (cat && cat.kind !== value) next.category_id = null
  }
  model.value = next
}
/** Empty date input → filter removed. */
const date = (v: string | number | null) => (v ? String(v) : null)
</script>

<template>
  <AppSelect
    :model-value="model.kind"
    :label="t('common.type')"
    :placeholder="t('transactions.filters.allTypes')"
    :options="kindOptions"
    @update:model-value="set('kind', $event)"
  />
  <AppSelect
    :model-value="model.category_id"
    :label="t('common.category')"
    :placeholder="t('transactions.filters.allCategories')"
    :options="categoryOptions"
    @update:model-value="set('category_id', $event)"
  />
  <AppSelect
    :model-value="model.wallet_id"
    :label="t('common.wallet')"
    :placeholder="t('transactions.filters.allWallets')"
    :options="walletOptions"
    @update:model-value="set('wallet_id', $event)"
  />
  <AppSelect
    v-if="members.length > 0"
    :model-value="model.created_by"
    :label="t('common.member')"
    :placeholder="t('transactions.filters.allMembers')"
    :options="memberOptions"
    @update:model-value="set('created_by', $event)"
  />
  <AppInput
    :model-value="model.from ?? ''"
    :label="t('transactions.filters.from')"
    type="date"
    :max="model.to ?? undefined"
    @update:model-value="set('from', date($event))"
  />
  <AppInput
    :model-value="model.to ?? ''"
    :label="t('transactions.filters.to')"
    type="date"
    :min="model.from ?? undefined"
    @update:model-value="set('to', date($event))"
  />
</template>
