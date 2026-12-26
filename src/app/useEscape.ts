import { useEffect } from 'react'

// Esc closes the sidebar that is over the content, unless a menu, a dialog or
// the search took it first; a held key that did something else does not. It
// listens on the document to come before the shortcuts of the window, the
// Reader's included.
export function useEscape(active: boolean, close: () => void) {
  useEffect(() => {
    if (!active) return
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.repeat || event.defaultPrevented) return
      event.preventDefault()
      close()
    }
    document.addEventListener('keydown', onKey)
    return () => document.removeEventListener('keydown', onKey)
  }, [active, close])
}
