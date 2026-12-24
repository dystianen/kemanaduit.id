/**
 * Shared state for every open <Modal>: only the top-most one handles Esc/Tab,
 * and the body scroll lock is released only when the last one closes.
 */
const stack: symbol[] = []

export function pushModal(id: symbol): void {
  stack.push(id)
  if (stack.length === 1) document.body.style.overflow = 'hidden'
}

export function removeModal(id: symbol): void {
  const i = stack.indexOf(id)
  if (i === -1) return
  stack.splice(i, 1)
  if (stack.length === 0) document.body.style.overflow = ''
}

export function isTopModal(id: symbol): boolean {
  return stack[stack.length - 1] === id
}
