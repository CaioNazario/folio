import { type RefObject, useEffect, useState } from 'react'
import type { Size } from './imageLayout'

// The size of `ref`'s element, kept up to date as the stage resizes (window,
// rotation, fullscreen).
export function useElementSize(ref: RefObject<HTMLElement | null>): Size {
  const [size, setSize] = useState<Size>({ width: 0, height: 0 })
  useEffect(() => {
    const node = ref.current
    if (!node || typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(([entry]) => {
      setSize({
        width: entry.contentRect.width,
        height: entry.contentRect.height,
      })
    })
    observer.observe(node)
    return () => observer.disconnect()
  }, [ref])
  return size
}
