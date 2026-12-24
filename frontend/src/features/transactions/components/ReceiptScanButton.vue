<script setup lang="ts">
import { Camera, LoaderCircle } from 'lucide-vue-next'
import { ref, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { api, ApiError } from '@/shared/api/client'
import type { ReceiptScan } from '@/shared/api/types'
import { prepareReceiptImage } from '../receiptImage'

const emit = defineEmits<{ scanned: [result: ReceiptScan] }>()
const session = useSessionStore()
const { t } = useI18n()
const input = useTemplateRef<HTMLInputElement>('input')
const busy = ref(false)
const error = ref<string | null>(null)

async function onPick(e: Event) {
  const el = e.target as HTMLInputElement
  const file = el.files?.[0]
  el.value = '' // the same photo can be picked again
  const gid = session.activeGroup?.id
  if (!file || gid == null) return
  busy.value = true
  error.value = null
  try {
    const body = await prepareReceiptImage(file)
    const result = await api<ReceiptScan>('POST', `/groups/${gid}/receipts/scan`, body)
    if (result.draft) emit('scanned', result)
    else error.value = t('transactions.scan.unreadable')
  } catch (err) {
    error.value = err instanceof ApiError ? err.message : t('transactions.scan.failed')
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <button
      type="button"
      data-test="receipt-scan"
      class="flex h-12 items-center justify-center gap-2 rounded-control border border-dashed border-fg-subtle/40 text-sm font-semibold text-fg-muted transition-colors hover:border-accent hover:text-fg disabled:opacity-70"
      :disabled="busy"
      :aria-busy="busy"
      @click="input?.click()"
    >
      <LoaderCircle
        v-if="busy"
        class="animate-spin"
        :size="18"
        :stroke-width="1.75"
        aria-hidden="true"
      />
      <Camera v-else :size="18" :stroke-width="1.75" aria-hidden="true" />
      {{ busy ? t('transactions.scan.reading') : t('transactions.scan.button') }}
    </button>
    <input
      ref="input"
      type="file"
      accept="image/*"
      class="hidden"
      data-test="receipt-file"
      @change="onPick"
    />
    <p v-if="error" class="text-sm text-expense" role="alert">{{ error }}</p>
  </div>
</template>
