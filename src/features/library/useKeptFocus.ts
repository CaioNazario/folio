import { type FocusEvent, useLayoutEffect, useRef } from 'react'
import { isAndroid } from '@/lib/platform'

// `at` is the row of the checkbox that has the focus, -1 for the search.
type Held = { panel: HTMLElement; field: HTMLElement; at: number }

const boxesOf = (panel: HTMLElement) => [...panel.querySelectorAll<HTMLElement>('input[type=checkbox]')]

// The checkbox that took the row or, with none left, the search of the menu;
// on Android, where that would open the keyboard, the panel.
function heirOf({ panel, at }: Held) {
  const boxes = boxesOf(panel)
  const box = boxes[Math.min(Math.max(at, 0), boxes.length - 1)]
  const search = isAndroid() ? null : panel.querySelector('input')
  return box ?? search ?? panel.closest<HTMLElement>('[role=dialog]')
}

// A focused field that left the panel leaves the focus on the page.
function handOn(held: Held) {
  if (document.activeElement === document.body) heirOf(held)?.focus()
}

/** For the fields of a panel, which may leave while focused. To be put on `onFocus` around them. */
export function useKeptFocus() {
  const held = useRef<Held | null>(null)
  useLayoutEffect(() => {
    const last = held.current
    if (!last) return
    // The rows move as the counts change.
    if (last.field.isConnected) {
      last.at = boxesOf(last.panel).indexOf(last.field)
      return
    }
    held.current = null
    handOn(last)
  })
  return ({ currentTarget, target }: FocusEvent<HTMLElement>) => {
    held.current = { panel: currentTarget, field: target, at: boxesOf(currentTarget).indexOf(target) }
  }
}
