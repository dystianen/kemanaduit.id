<script setup lang="ts">
import { Camera, Images, LoaderCircle } from 'lucide-vue-next'
import { ref, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSessionStore } from '@/features/auth/store'
import { api, ApiError } from '@/shared/api/client'
import type { ReceiptScan } from '@/shared/api/types'
import { prepareReceiptImage } from '../receiptImage'

const emit = defineEmits<{ scanned: [result: ReceiptScan] }>()
const session = useSessionStore()
const { t } = useI18n()
const camera = useTemplateRef<HTMLInputElement>('camera')
const gallery = useTemplateRef<HTMLInputElement>('gallery')
const busy = ref(false)
const btn =
  'flex h-12 items-center justify-center gap-2 rounded-control border border-dashed border-fg-subtle/40 text-sm font-semibold text-fg-muted transition-colors hover:border-accent hover:text-fg'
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
    <div
      v-if="busy"
      class="flex h-12 items-center justify-center gap-2 rounded-control border border-dashed border-fg-subtle/40 text-sm font-semibold text-fg-muted"
      role="status"
      aria-live="polite"
    >
      <LoaderCircle class="animate-spin" :size="18" :stroke-width="1.75" aria-hidden="true" />
      {{ t('transactions.scan.reading') }}
    </div>
    <div v-else class="grid grid-cols-2 gap-2">
      <button type="button" data-test="receipt-scan" :class="btn" @click="camera?.click()">
        <Camera :size="18" :stroke-width="1.75" aria-hidden="true" />
        {{ t('transactions.scan.camera') }}
      </button>
      <button type="button" data-test="receipt-gallery" :class="btn" @click="gallery?.click()">
        <Images :size="18" :stroke-width="1.75" aria-hidden="true" />
        {{ t('transactions.scan.gallery') }}
      </button>
    </div>
    <!-- capture opens the camera straight away; without it Android's installed app only offers the gallery -->
    <input
      ref="camera"
      type="file"
      accept="image/*"
      capture="environment"
      class="hidden"
      data-test="receipt-camera-file"
      @change="onPick"
    />
    <input
      ref="gallery"
      type="file"
      accept="image/*"
      class="hidden"
      data-test="receipt-file"
      @change="onPick"
    />
    <p v-if="error" class="text-sm text-expense" role="alert">{{ error }}</p>
  </div>
</template>
