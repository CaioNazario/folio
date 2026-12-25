import { useLayoutEffect, useRef } from 'react'
import type { Mounted } from './useBookShadow'

// A <details> of the book was opened or closed. `toggle` does not bubble, so
// it is heard on the way down, like the `load` of an image.
export function useDetailsToggle(mounted: Mounted | null, onToggle: () => void) {
  const latest = useRef(onToggle)
  useLayoutEffect(() => {
    latest.current = onToggle
  })
  useLayoutEffect(() => {
    if (!mounted) return
    const heard = () => latest.current()
    mounted.content.addEventListener('toggle', heard, true)
    return () => mounted.content.removeEventListener('toggle', heard, true)
  }, [mounted])
}
