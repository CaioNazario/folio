import type { KeyboardEvent } from 'react'

const STEPS: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 }

const ARROWS = new Set(['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight'])

// A group of radios is one field, its checked one.
const FIELDS = 'input:not([type=radio]:not(:checked))'

const isRadio = (target: EventTarget | undefined): target is HTMLInputElement => target instanceof HTMLInputElement && target.type === 'radio'

const isLastRadio = (radio: HTMLInputElement) => [...(radio.closest('[role=radiogroup]')?.querySelectorAll('input') ?? [])].at(-1) === radio

// A key held down stops before the radios, as reaching one and going on would
// change the choice.
function walk(event: KeyboardEvent<HTMLElement>, step: number) {
  event.preventDefault()
  const fields = [...event.currentTarget.querySelectorAll<HTMLInputElement>(FIELDS)]
  const at = fields.indexOf(document.activeElement as HTMLInputElement)
  const next = fields[Math.max(0, at + step)]
  if (event.repeat && isRadio(next)) return
  next?.focus()
}

// Among radios the arrows are the browser's, but a held one does nothing and
// down from the last goes on to the next field instead of around.
function amongRadios(event: KeyboardEvent<HTMLElement>, radio: HTMLInputElement) {
  if (!ARROWS.has(event.key)) return
  if (event.repeat) return event.preventDefault()
  if (event.key === 'ArrowDown' && isLastRadio(radio)) walk(event, 1)
}

/** Up and down walk through the fields of a panel. */
export function walkFields(event: KeyboardEvent<HTMLElement>) {
  // While text is being composed, the arrows choose among the candidates.
  if (event.nativeEvent.isComposing) return
  if (isRadio(event.target)) return amongRadios(event, event.target)
  const step = STEPS[event.key]
  if (step) walk(event, step)
}
