import type { KeyboardEvent } from 'react'

const STEPS: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 }

/** Up and down walk through the fields of a panel. */
export function walkFields(event: KeyboardEvent<HTMLElement>) {
  const step = STEPS[event.key]
  // While text is being composed, the arrows choose among the candidates.
  if (!step || event.nativeEvent.isComposing) return
  event.preventDefault()
  const fields = [...event.currentTarget.querySelectorAll('input')]
  const at = fields.indexOf(document.activeElement as HTMLInputElement)
  fields[Math.max(0, at + step)]?.focus()
}
