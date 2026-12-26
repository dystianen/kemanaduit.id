import { ref } from 'vue'

/**
 * "Hide amounts" (the eye in the header): every displayed rupiah amount becomes `Rp•••••`,
 * so the app can be opened next to other people. Per device (localStorage), never sent to the
 * server. Inputs and exports keep real numbers (`formatRupiahExact`).
 */
const HIDDEN_KEY = 'kd:amounts-hidden'
const ON_OPEN_KEY = 'kd:hide-amounts-on-open'

export const MASK = '•••••'

function read(key: string): boolean {
  try {
    return localStorage.getItem(key) === '1'
  } catch {
    return false
  }
}

function write(key: string, on: boolean) {
  try {
    if (on) localStorage.setItem(key, '1')
    else localStorage.removeItem(key)
  } catch {
    // Storage disabled: applies to this visit only.
  }
}

/** Always start hidden when the user asked for it; otherwise remember the last choice. */
export const hideOnOpen = ref(read(ON_OPEN_KEY))
export const amountsHidden = ref(hideOnOpen.value || read(HIDDEN_KEY))

export function setAmountsHidden(on: boolean) {
  amountsHidden.value = on
  write(HIDDEN_KEY, on)
}

export function setHideOnOpen(on: boolean) {
  hideOnOpen.value = on
  write(ON_OPEN_KEY, on)
  if (on) setAmountsHidden(true)
}

/** Test hook: back to the stored state. */
export function reloadPrivacy() {
  hideOnOpen.value = read(ON_OPEN_KEY)
  amountsHidden.value = hideOnOpen.value || read(HIDDEN_KEY)
}
