import { computed, ref } from 'vue'
import type { Tx } from '@/shared/api/types'

const open = ref(false)
const editing = ref<Tx | null>(null)

/**
 * App-wide "add/edit transaction" modal state. `TxComposer` (mounted once in the dashboard
 * layout) renders the modal; the FAB, page header, Overview hero and list rows only call these.
 */
export function useTxComposer() {
  return {
    open: computed(() => open.value),
    editing: computed(() => editing.value),
    openNew: () => {
      editing.value = null
      open.value = true
    },
    openEdit: (tx: Tx) => {
      editing.value = tx
      open.value = true
    },
    close: () => {
      open.value = false
    },
  }
}
