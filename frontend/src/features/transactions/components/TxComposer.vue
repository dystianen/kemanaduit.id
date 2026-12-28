<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAppConfig } from '@/features/auth/api'
import { useSessionStore } from '@/features/auth/store'
import { useCategories } from '@/features/categories/api'
import { useWallets } from '@/features/wallets/api'
import { ApiError } from '@/shared/api/client'
import { useToast } from '@/shared/ui/useToast'
import { useCreateTransaction, useUpdateTransaction } from '../api'
import { useTxComposer } from '../composer'
import { txPatch, type TxFormPayload } from '../patch'
import QuickEntryModal from './QuickEntryModal.vue'
import TxFormModal from './TxFormModal.vue'

const session = useSessionStore()
const route = useRoute()
const router = useRouter()
const toast = useToast()
const composer = useTxComposer()
const { t } = useI18n()

const gid = computed(() => session.activeGroup?.id)
// Fetched only once the modal is first opened; then kept fresh by vue-query.
const wanted = ref(false)
const categories = useCategories(() => (wanted.value ? gid.value : null))
const wallets = useWallets(() => (wanted.value ? gid.value : null))
const create = useCreateTransaction(gid)
const update = useUpdateTransaction(gid)

const error = ref<string | null>(null)
const submitting = computed(() => create.isPending.value || update.isPending.value)

watch(
  () => [composer.open.value, composer.mode.value] as const,
  ([open]) => {
    if (open) wanted.value = true
    error.value = null
  },
)

// The open form refers to the old group's categories/wallets.
watch(gid, (now, before) => {
  if (now !== before) composer.close()
})

// Deep link: /dashboard/transactions?new=1 opens the modal, then drops the param.
watch(
  () => route.query.new,
  (v) => {
    if (v == null) return
    composer.openNew()
    const query = { ...route.query }
    delete query.new
    void router.replace({ query })
  },
  { immediate: true },
)

const messageOf = (e: unknown) => (e instanceof ApiError ? e.message : t('transactions.saveFailed'))

async function onSubmit(payload: TxFormPayload) {
  error.value = null
  const editing = composer.editing.value
  try {
    if (editing) {
      const patch = txPatch(editing, payload)
      if (Object.keys(patch).length > 0) await update.mutateAsync({ id: editing.id, patch })
    } else {
      await create.mutateAsync(payload)
    }
    composer.close()
    toast.success(t('transactions.saved'))
  } catch (e) {
    // Validation errors belong next to the form; others are also announced as a toast.
    error.value = messageOf(e)
    if (!(e instanceof ApiError && e.status === 422)) toast.error(error.value)
  }
}
const config = useAppConfig()
</script>

<template>
  <QuickEntryModal
    :open="composer.open.value && composer.mode.value === 'quick'"
    :gid="gid"
    :categories="categories.data.value ?? []"
    :wallets="wallets.data.value ?? []"
    :scan="config.data.value?.receipt_scan === true"
    @full="composer.openForm"
    @close="composer.close()"
  />
  <TxFormModal
    :open="composer.open.value && composer.mode.value === 'form'"
    :initial="composer.editing.value ?? undefined"
    :draft="composer.draft.value"
    :categories="categories.data.value ?? []"
    :wallets="wallets.data.value ?? []"
    :error="error"
    :submitting="submitting"
    :scan="config.data.value?.receipt_scan === true"
    @submit="onSubmit"
    @close="composer.close()"
  />
</template>
