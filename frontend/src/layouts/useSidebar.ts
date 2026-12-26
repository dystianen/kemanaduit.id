import { ref, watch } from 'vue'

/** Desktop (≥1024 px) sidebar: expanded shows labels next to the icons; collapsed is the icon rail. */
const KEY = 'kd:sidebar-expanded'

function read(): boolean {
  try {
    // Expanded until the user collapses it: labels are clearer for new users.
    return localStorage.getItem(KEY) !== 'false'
  } catch {
    return true
  }
}

const expanded = ref(read())
watch(expanded, (v) => {
  try {
    localStorage.setItem(KEY, String(v))
  } catch {
    // Storage disabled: the choice lasts for this visit.
  }
})

export function useSidebar() {
  return { expanded, toggle: () => (expanded.value = !expanded.value) }
}
