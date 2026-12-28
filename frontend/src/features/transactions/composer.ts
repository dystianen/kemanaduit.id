import { computed, ref } from 'vue'
import type { Tx } from '@/shared/api/types'
import type { TxFormPayload } from './patch'

const open = ref(false)
const editing = ref<Tx | null>(null)
/** New entries start in quick entry (type it like a chat); the full form is one tap away. */
const mode = ref<'quick' | 'form'>('quick')
/** What quick entry had read when the user switched to the full form. */
const draft = ref<Partial<TxFormPayload> | null>(null)

/**
 * App-wide "add/edit transaction" modal state. `TxComposer` (mounted once in the dashboard
 * layout) renders the modal; the FAB, page header, Overview hero and list rows only call these.
 */
export function useTxComposer() {
  return {
    open: computed(() => open.value),
    editing: computed(() => editing.value),
    mode: computed(() => mode.value),
    draft: computed(() => draft.value),
    openNew: () => {
      editing.value = null
      draft.value = null
      mode.value = 'quick'
      open.value = true
    },
    /** The full form for a new entry, optionally prefilled. */
    openForm: (prefill: Partial<TxFormPayload> | null = null) => {
      editing.value = null
      draft.value = prefill
      mode.value = 'form'
      open.value = true
    },
    openEdit: (tx: Tx) => {
      editing.value = tx
      draft.value = null
      mode.value = 'form'
      open.value = true
    },
    close: () => {
      open.value = false
    },
  }
}
