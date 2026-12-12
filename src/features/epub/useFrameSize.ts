import { useLayoutEffect, useState } from 'react'
import type { Size } from './geometry'

const sameSize = (size: Size, node: HTMLElement) => size.width === node.clientWidth && size.height === node.clientHeight

// The size of the page element, kept up to date as the stage resizes (window,
// rotation, fullscreen); a change makes the chapter paginate again.
export function useFrameSize(node: HTMLElement | null): Size {
  const [size, setSize] = useState<Size>({ width: 0, height: 0 })
  useLayoutEffect(() => {
    if (!node) return
    const measure = () => setSize((now) => (sameSize(now, node) ? now : { width: node.clientWidth, height: node.clientHeight }))
    measure()
    if (typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(measure)
    observer.observe(node)
    return () => observer.disconnect()
  }, [node])
  return size
}
