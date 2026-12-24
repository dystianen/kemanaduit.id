import { computed, nextTick, ref } from 'vue'
import { formatRupiah, parseRupiahInput } from './format'

const MAX_DIGITS = 15 // still a safe integer

/** `"25000"` → `"25.000"` (thousand separators, no "Rp"). */
const groupDigits = (digits: string) => (digits ? formatRupiah(Number(digits)).slice(2) : '')

/**
 * Rupiah text field state: the user types digits, the field shows `25.000`.
 * Bind `model` with `v-model` and `onInput` to `@input` (keeps the caret in place).
 */
export function useRupiahInput(opts: { allowNegative?: boolean; onChange?: () => void } = {}) {
  const text = ref('')

  function format(raw: string): string {
    const negative = opts.allowNegative === true && raw.trim().startsWith('-')
    const digits = raw
      .replace(/\D/g, '')
      .replace(/^0+(?=\d)/, '')
      .slice(0, MAX_DIGITS)
    return (negative ? '-' : '') + groupDigits(digits)
  }

  const model = computed({
    get: () => text.value,
    set: (v: string | number | null) => {
      text.value = format(String(v ?? ''))
      opts.onChange?.()
    },
  })

  /** After re-formatting, keep the caret behind the same number of digits. */
  function onInput(e: Event) {
    const el = e.target as HTMLInputElement
    const digitsBefore = el.value
      .slice(0, el.selectionStart ?? el.value.length)
      .replace(/\D/g, '').length
    void nextTick(() => {
      if (el.value !== text.value) el.value = text.value
      if (document.activeElement !== el) return
      let pos = text.value.startsWith('-') ? 1 : 0
      for (let seen = 0; pos < el.value.length && seen < digitsBefore; pos++) {
        if (/\d/.test(el.value[pos])) seen++
      }
      el.setSelectionRange(pos, pos)
    })
  }

  /** Sets the field from a number (`null` clears it). */
  function setValue(n: number | null) {
    text.value = n == null ? '' : format(String(Math.trunc(n)))
  }

  /** Parsed amount, or `null` when the field is empty. */
  function value(): number | null {
    const negative = text.value.startsWith('-')
    const n = parseRupiahInput(negative ? text.value.slice(1) : text.value)
    return n == null ? null : negative ? -n : n
  }

  return { text, model, onInput, setValue, value }
}
