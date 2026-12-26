<script setup lang="ts">
import { Plus } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { useCategories } from '@/features/categories/api'
import { useRecurring, useSaveRecurring } from '@/features/recurring/api'
import RecurringFormModal from '@/features/recurring/components/RecurringFormModal.vue'
import { useWallets } from '@/features/wallets/api'
import { ApiError } from '@/shared/api/client'
import type { RecurringInput } from '@/shared/api/types'
import { formatRupiah } from '@/shared/lib/format'
import { formatShortDate, todayInTimezone, toIsoDate } from '@/shared/lib/period'
import AppButton from '@/shared/ui/AppButton.vue'
import { useToast } from '@/shared/ui/useToast'

const session = useSessionStore()
const toast = useToast()
const { t } = useI18n()
const gid = computed(() => session.activeGroup?.id)

const list = useRecurring(gid)
const categories = useCategories(gid)
const wallets = useWallets(gid)
const save = useSaveRecurring(gid)
const today = computed(() => toIsoDate(todayInTimezone(session.me?.timezone ?? 'Asia/Jakarta')))
const items = computed(() => list.data.value ?? [])

const formOpen = ref(false)
const formError = ref<string | null>(null)
async function onSubmit(input: RecurringInput) {
  formError.value = null
  try {
    await save.mutateAsync({ id: null, input })
    formOpen.value = false
    toast.success(t('recurring.saved'))
  } catch (e) {
    formError.value = e instanceof ApiError ? e.message : t('common.saveFailed')
  }
}
</script>

<template>
  <div class="flex flex-col gap-3" data-test="setup-recurring">
    <p class="text-sm text-fg-muted">{{ t('setup.recurring.examples') }}</p>
    <ul v-if="items.length" class="flex flex-col gap-2">
      <li
        v-for="r in items"
        :key="r.id"
        class="flex items-center gap-3 rounded-inner bg-glass px-3 py-2.5"
        data-test="setup-recurring-item"
      >
        <span class="shrink-0 text-lg leading-none" aria-hidden="true">{{
          r.category?.icon ?? '🔁'
        }}</span>
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm font-semibold text-fg">{{ r.note || r.category?.name }}</p>
          <p class="text-xs text-fg-subtle">
            {{ t('setup.recurring.next', { date: formatShortDate(r.next_on) }) }}
          </p>
        </div>
        <span
          :class="[
            'shrink-0 text-sm font-semibold tabular-nums',
            r.kind === 'income' ? 'text-income' : 'text-expense',
          ]"
          >{{ r.kind === 'income' ? '+' : '−' }}{{ formatRupiah(r.amount) }}</span
        >
      </li>
    </ul>
    <AppButton
      variant="ghost"
      class="self-start"
      aria-haspopup="dialog"
      data-test="setup-recurring-add"
      @click="
        () => {
          formError = null
          formOpen = true
        }
      "
    >
      <Plus :size="18" :stroke-width="1.75" aria-hidden="true" />
      {{ t('setup.recurring.add') }}
    </AppButton>
    <RecurringFormModal
      :open="formOpen"
      :categories="categories.data.value ?? []"
      :wallets="wallets.data.value ?? []"
      :today="today"
      :error="formError"
      :submitting="save.isPending.value"
      @submit="onSubmit"
      @close="formOpen = false"
    />
  </div>
</template>
