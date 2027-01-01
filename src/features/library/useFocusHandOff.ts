import { type RefObject, useCallback } from 'react'

// For a button that leaves by itself: if it had the focus, the focus goes to
// `targetRef` rather than to the page.
export function useFocusHandOff(targetRef: RefObject<HTMLElement | null>) {
  return useCallback(
    (button: HTMLElement | null) => () => {
      if (button && document.activeElement === button) targetRef.current?.focus()
    },
    [targetRef],
  )
}
