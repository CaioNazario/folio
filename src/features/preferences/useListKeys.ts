import type { KeyboardEvent } from 'react'
import { type FontOption, topShowing } from './fontOptions'

type ListKeys = {
  shown: FontOption[]
  chosen: string | null
  active: number | null
  setActive: (index: number) => void
  onChoose: (family: string | null) => void
  top: number
  scrollTo: (top: number) => void
  rowHeight: number
}

const STEPS: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 }

const within = (index: number, total: number) => Math.max(0, Math.min(total - 1, index))

// Arrows move from the active option, or from the chosen one, and the list
// follows; Enter chooses the active option.
export function useListKeys({ shown, chosen, active, ...list }: ListKeys) {
  const moveBy = (step: number) => {
    const from = active ?? shown.findIndex((option) => option.family === chosen)
    const next = within(from + step, shown.length)
    list.setActive(next)
    list.scrollTo(topShowing(list.top, next, list.rowHeight))
  }
  const chooseActive = () => {
    const option = active === null ? undefined : shown[active]
    if (option) list.onChoose(option.family)
  }
  return (event: KeyboardEvent) => {
    // The keys of an input method composing text are its own.
    if (event.nativeEvent.isComposing) return
    if (event.key !== 'Enter' && !(event.key in STEPS)) return
    event.preventDefault()
    if (event.key === 'Enter') return chooseActive()
    moveBy(STEPS[event.key])
  }
}
