import { type RefObject, useLayoutEffect } from 'react'

/** Whether the focus is on nothing in particular: nowhere, or on the panel itself. */
export function isFocusAdrift() {
  const focused = document.activeElement
  return focused === null || focused === document.body || focused.getAttribute('role') === 'dialog'
}

// Opening a part removes the control that had the focus: without a search field
// to take it, the list that opened does.
export function useFocusWhenAdrift(ref: RefObject<HTMLElement | null>, wanted: boolean) {
  useLayoutEffect(() => {
    if (wanted && isFocusAdrift()) ref.current?.focus({ preventScroll: true })
  }, [ref, wanted])
}
