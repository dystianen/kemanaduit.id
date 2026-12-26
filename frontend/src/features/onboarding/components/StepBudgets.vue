<script setup lang="ts">
import { CircleCheck } from 'lucide-vue-next'
import { computed, ref, shallowRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { useCategories, useSetBudget } from '@/features/categories/api'
import { ApiError } from '@/shared/api/client'
import type { Category } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { useRupiahInput } from '@/shared/lib/useRupiahInput'
import AppInput from '@/shared/ui/AppInput.vue'
import { useToast } from '@/shared/ui/useToast'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)

const categories = useCategories(gid)
const setBudget = useSetBudget(gid)

interface Row {
  cat: Category
  input: ReturnType<typeof useRupiahInput>
}
// shallowRef: the inputs hold refs that must not be unwrapped.
const rows = shallowRef<Row[]>([])
watch(
  () => categories.data.value,
  (cats) => {
    if (!cats || rows.value.length) return
    rows.value = cats
      .filter((c) => c.kind === 'expense')
      .map((cat) => {
        const input = useRupiahInput()
        input.setValue(cat.monthly_budget)
        return { cat, input }
      })
  },
  { immediate: true },
)

const saved = ref(new Set<number>())
const savingId = ref<number | null>(null)

/** Saves a row when it changed: an amount sets the budget, an empty field removes it. */
async function save(r: Row) {
  const amount = r.input.value()
  const current = categories.data.value?.find((c) => c.id === r.cat.id)?.monthly_budget ?? null
  const next = amount != null && amount > 0 ? amount : null
  if (next === current) return
  savingId.value = r.cat.id
  try {
    await setBudget.mutateAsync({ id: r.cat.id, amount: next })
    saved.value = new Set(saved.value).add(r.cat.id)
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('common.saveFailed'))
  } finally {
    savingId.value = null
  }
}

const total = computed(() =>
  (categories.data.value ?? []).reduce((sum, c) => sum + (c.monthly_budget ?? 0), 0),
)
</script>

<template>
  <div class="flex flex-col gap-3" data-test="setup-budgets">
    <ul class="flex flex-col gap-2">
      <li
        v-for="r in rows"
        :key="r.cat.id"
        class="flex flex-wrap items-center gap-x-3 gap-y-2 rounded-inner bg-glass px-3 py-2 sm:flex-nowrap"
        data-test="setup-budget"
      >
        <span class="w-6 shrink-0 text-center text-lg leading-none" aria-hidden="true">{{
          r.cat.icon
        }}</span>
        <span class="min-w-0 flex-1 truncate text-sm text-fg">{{ r.cat.name }}</span>
        <div class="order-last w-full sm:order-none sm:w-52 sm:shrink-0">
          <AppInput
            v-model="r.input.model.value"
            class="tabular-nums"
            prefix="Rp"
            inputmode="numeric"
            autocomplete="off"
            placeholder="0"
            :aria-label="t('setup.budgets.aria', { name: r.cat.name })"
            :data-test="`setup-budget-${r.cat.id}`"
            @input.capture="r.input.onInput"
            @blur="save(r)"
            @keydown.enter.prevent="save(r)"
          />
        </div>
        <span class="grid size-4 shrink-0 place-items-center">
          <CircleCheck
            v-if="saved.has(r.cat.id) && savingId !== r.cat.id"
            :size="16"
            :stroke-width="2"
            class="text-income"
            :aria-label="t('setup.budgets.saved')"
          />
        </span>
      </li>
    </ul>
    <p v-if="total > 0" class="text-sm text-fg-muted" aria-live="polite">
      {{ t('setup.budgets.total', { amount: formatRupiah(total) }) }}
    </p>
  </div>
</template>
