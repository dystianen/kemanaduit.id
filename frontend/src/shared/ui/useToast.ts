import { readonly, ref } from 'vue'

export type ToastTone = 'success' | 'error' | 'info'

export interface ToastItem {
  id: number
  message: string
  tone: ToastTone
}

const items = ref<ToastItem[]>([])
let seq = 0

function dismiss(id: number) {
  items.value = items.value.filter((t) => t.id !== id)
}

function show(message: string, tone: ToastTone = 'info', timeoutMs = 4000) {
  const id = ++seq
  items.value = [...items.value.slice(-2), { id, message, tone }]
  if (timeoutMs > 0) setTimeout(() => dismiss(id), timeoutMs)
  return id
}

/** App-wide toast queue (max 3 visible). Rendered once by `<Toast />` in App.vue. */
export function useToast() {
  return {
    toasts: readonly(items),
    show,
    success: (message: string) => show(message, 'success'),
    error: (message: string) => show(message, 'error', 6000),
    dismiss,
  }
}
