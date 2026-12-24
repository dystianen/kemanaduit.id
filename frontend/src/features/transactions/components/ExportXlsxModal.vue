<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { FileSpreadsheet } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { ApiError } from '@/shared/api/client'
import { intlTag } from '@/shared/i18n'
import type { Category, Member, Wallet } from '@/shared/api/types'
import AppButton from '@/shared/ui/AppButton.vue'
import Modal from '@/shared/ui/Modal.vue'
import { useToast } from '@/shared/ui/useToast'
import {
  buildExportQuery,
  describeFilters,
  downloadXlsx,
  EXPORT_PERIODS,
  exportRange,
  rangeLabel,
  type ExportPeriod,
} from '../exportXlsx'
import type { TxFilters } from '../filters'

const props = withDefaults(
  defineProps<{
    open: boolean
    gid: number | null | undefined
    filters: TxFilters
    /** User's calendar date, `YYYY-MM-DD`. */
    today: string
    startDay: number
    categories?: Category[]
    wallets?: Wallet[]
    members?: Member[]
    /** Rows matching the page filters, when known. */
    count?: number | null
    /** More rows exist than `count` (list not fully loaded). */
    countIsLowerBound?: boolean
  }>(),
  {
    categories: () => [],
    wallets: () => [],
    members: () => [],
    count: null,
    countIsLowerBound: false,
  },
)
const emit = defineEmits<{ close: [] }>()
const toast = useToast()
const { t } = useI18n()

const period = ref<ExportPeriod>('filter')
const busy = ref(false)
watch(
  () => props.open,
  (open) => {
    if (open) period.value = 'filter'
  },
)

const range = computed(() => exportRange(period.value, props.filters, props.today, props.startDay))
const filterParts = computed(() =>
  describeFilters(props.filters, {
    category: props.categories.find((c) => c.id === props.filters.category_id)?.name,
    wallet: props.wallets.find((w) => w.id === props.filters.wallet_id)?.name,
    member: props.members.find((m) => m.user_id === props.filters.created_by)?.display_name,
  }),
)
/** The page count only describes the page's own range. */
const countLabel = computed(() => {
  if (period.value !== 'filter' || props.count == null) return null
  const n = props.count.toLocaleString(intlTag())
  const key = props.countIsLowerBound ? 'countMore' : 'countApprox'
  return t(`transactions.exportModal.${key}`, { n }, props.count)
})

async function download() {
  if (props.gid == null || busy.value) return
  busy.value = true
  try {
    const query = buildExportQuery(props.filters, period.value, props.today, props.startDay)
    await downloadXlsx(props.gid, query)
    toast.success(t('transactions.exportModal.downloaded'))
    emit('close')
  } catch (e) {
    toast.error(e instanceof ApiError ? e.message : t('transactions.exportModal.failed'))
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <Modal
    :open="open"
    :title="t('transactions.exportModal.title')"
    :description="t('transactions.exportModal.description')"
    size="sm"
    @close="emit('close')"
  >
    <div class="flex flex-col gap-5">
      <fieldset class="flex flex-col gap-2">
        <legend class="mb-2 text-sm font-semibold text-fg">
          {{ t('transactions.exportModal.period') }}
        </legend>
        <div
          class="flex flex-wrap gap-2"
          role="radiogroup"
          :aria-label="t('transactions.exportModal.periodAria')"
        >
          <button
            v-for="o in EXPORT_PERIODS"
            :key="o.value"
            type="button"
            role="radio"
            :aria-checked="period === o.value"
            :data-autofocus="period === o.value ? '' : undefined"
            :class="[
              'h-11 rounded-full px-4 text-sm font-semibold transition-colors',
              period === o.value
                ? 'bg-fg text-on-accent'
                : 'glass text-fg-muted hover:bg-glass-strong hover:text-fg',
            ]"
            @click="period = o.value"
          >
            {{ t(o.labelKey) }}
          </button>
        </div>
      </fieldset>

      <div class="glass flex gap-3 rounded-inner p-4" data-testid="export-summary">
        <FileSpreadsheet
          class="mt-0.5 shrink-0 text-accent"
          :size="22"
          :stroke-width="1.75"
          aria-hidden="true"
        />
        <div class="flex min-w-0 flex-col gap-1 text-sm">
          <p class="font-semibold text-fg">{{ rangeLabel(range) }}</p>
          <p class="text-fg-muted">
            {{
              filterParts.length
                ? filterParts.join(' · ')
                : t('transactions.exportModal.allFilters')
            }}
          </p>
          <p v-if="countLabel" class="text-fg-subtle tabular-nums">{{ countLabel }}</p>
        </div>
      </div>
    </div>

    <template #footer>
      <AppButton variant="ghost" :disabled="busy" @click="emit('close')">{{
        t('common.cancel')
      }}</AppButton>
      <AppButton variant="primary" :loading="busy" :disabled="gid == null" @click="download">
        {{ t('transactions.exportModal.download') }}
      </AppButton>
    </template>
  </Modal>
</template>
