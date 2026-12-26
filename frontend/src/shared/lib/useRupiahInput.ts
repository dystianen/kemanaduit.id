import { computed, ref } from 'vue'
import { formatRupiahExact, parseRupiahInput } from './format'

const MAX_DIGITS = 15 // still a safe integer

/** `"25000"` → `"25.000"` (thousand separators, no "Rp"). */
const groupDigits = (digits: string) => (digits ? formatRupiahExact(Number(digits)).slice(2) : '')

/**
 * Rupiah text field state: the user types digits, the field shows `25.000`.
 * Bind `model` with `v-model` and `onInput` to `@input.capture` (keeps the caret in place).
 * Capture matters: it runs before `v-model`'s own listener. In a real browser Vue re-renders
 * between the two listeners, and that re-render would move the caret to the end first.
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

  /** What the field showed before the current edit (the setter runs before `onInput`). */
  let before = ''

  const model = computed({
    get: () => text.value,
    set: (v: string | number | null) => {
      before = text.value
      text.value = format(String(v ?? ''))
      opts.onChange?.()
    },
  })

  const digitCount = (s: string) => s.replace(/\D/g, '').length

  /** Caret index right after the `n`-th digit of `s`. */
  function caretAfterDigits(s: string, n: number): number {
    let pos = s.startsWith('-') ? 1 : 0
    for (let seen = 0; pos < s.length && seen < n; pos++) {
      if (/\d/.test(s[pos]!)) seen++
    }
    return pos
  }

  function placeCaret(el: HTMLInputElement, pos: number) {
    if (document.activeElement !== el) return
    el.setSelectionRange(pos, pos)
  }

  /**
   * Re-formats while the user types and keeps the caret behind the same digit. The field is
   * written here, in the input event itself, so Vue finds nothing to change afterwards; a
   * later write would move the caret to the end. Android keyboards sync their own caret a
   * moment after the event, so the position is set once more on the next task.
   */
  function onInput(e: Event) {
    const el = e.target as HTMLInputElement
    const raw = el.value
    // Works whether or not `v-model` already saw this edit.
    if (text.value !== format(raw)) {
      before = text.value
      text.value = format(raw)
      opts.onChange?.()
    }
    let digitsBefore = digitCount(raw.slice(0, el.selectionStart ?? raw.length))
    const inputType = (e as InputEvent).inputType ?? ''
    let handled = false

    // Deleting only a separator: delete the digit next to it instead, as the user meant.
    if (
      inputType.startsWith('delete') &&
      before !== '' &&
      digitCount(raw) === digitCount(before) &&
      raw.length < before.length
    ) {
      const negative = raw.trim().startsWith('-')
      const digits = raw.replace(/\D/g, '')
      const at = inputType === 'deleteContentForward' ? digitsBefore : digitsBefore - 1
      if (at >= 0 && at < digits.length) {
        const next = digits.slice(0, at) + digits.slice(at + 1)
        text.value = format((negative ? '-' : '') + next)
        digitsBefore = at
        handled = true
        opts.onChange?.()
      }
    }

    // Leading zeros were dropped: keep the caret behind the same remaining digits.
    const dropped = handled ? 0 : digitCount(raw) - digitCount(text.value)
    if (dropped > 0) digitsBefore = Math.max(0, digitsBefore - dropped)

    if (el.value !== text.value) el.value = text.value
    const pos = caretAfterDigits(text.value, digitsBefore)
    placeCaret(el, pos)
    setTimeout(() => {
      if (el.value === text.value) placeCaret(el, pos)
    }, 0)
    before = text.value
  }

  /** Sets the field from a number (`null` clears it). */
  function setValue(n: number | null) {
    text.value = n == null ? '' : format(String(Math.trunc(n)))
    before = text.value
  }

  /** Parsed amount, or `null` when the field is empty. */
  function value(): number | null {
    const negative = text.value.startsWith('-')
    const n = parseRupiahInput(negative ? text.value.slice(1) : text.value)
    return n == null ? null : negative ? -n : n
  }

  return { text, model, onInput, setValue, value }
}
