import { readonly, ref } from 'vue'

export type ToastTone = 'success' | 'error' | 'info'

/** Optional button in the toast, e.g. "Undo". Clicking it runs `run` and closes the toast. */
export interface ToastAction {
  label: string
  run: () => void
}

export interface ToastItem {
  id: number
  message: string
  tone: ToastTone
  action?: ToastAction
}

const items = ref<ToastItem[]>([])
let seq = 0

function dismiss(id: number) {
  items.value = items.value.filter((t) => t.id !== id)
}

function show(message: string, tone: ToastTone = 'info', timeoutMs = 4000, action?: ToastAction) {
  const id = ++seq
  items.value = [...items.value.slice(-2), { id, message, tone, action }]
  if (timeoutMs > 0) setTimeout(() => dismiss(id), timeoutMs)
  return id
}

/** App-wide toast queue (max 3 visible). Rendered once by `<Toast />` in App.vue. */
export function useToast() {
  return {
    toasts: readonly(items),
    show,
    success: (message: string) => show(message, 'success'),
    /** Success toast with an action button; stays a little longer so there is time to tap it. */
    successWithAction: (message: string, action: ToastAction) =>
      show(message, 'success', 8000, action),
    error: (message: string) => show(message, 'error', 6000),
    dismiss,
  }
}
