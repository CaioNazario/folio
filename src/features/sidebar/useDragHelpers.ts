import { type RefObject, useCallback, useMemo, useRef } from 'react'
import { pathKey } from './sidebarData'
import type { FolderRef } from './types'

/** How long the cursor rests on a closed folder before it opens. */
export const SPRING_MS = 1000
/** The band at the top and bottom of the list where it scrolls by itself. */
export const EDGE_PX = 36

// Opens the folder the dragged document rests on (Design/specs/03-sidebar.md,
// "Arrastar para mover").
export function useSpringOpen(open: (folder: FolderRef) => void) {
  const current = useRef<{ key: string; timer: ReturnType<typeof setTimeout> } | null>(null)
  const cancel = useCallback(() => {
    if (current.current) clearTimeout(current.current.timer)
    current.current = null
  }, [])
  const hover = useCallback(
    (folder: FolderRef | null) => {
      if (folder && current.current?.key === pathKey(folder.path)) return
      cancel()
      if (folder) current.current = { key: pathKey(folder.path), timer: setTimeout(() => open(folder), SPRING_MS) }
    },
    [cancel, open],
  )
  return useMemo(() => ({ hover, cancel }), [hover, cancel])
}

// How fast the list scrolls with the cursor at `y`: negative near the top,
// positive near the bottom, faster closer to the edge.
function edgeSpeed(area: HTMLElement, y: number) {
  const { top, bottom } = area.getBoundingClientRect()
  if (bottom - top <= 2 * EDGE_PX) return 0
  if (y < top + EDGE_PX) return -(top + EDGE_PX - y) / 3
  if (y > bottom - EDGE_PX) return (y - (bottom - EDGE_PX)) / 3
  return 0
}

// Scrolls the list while the dragged document is held near its edges.
export function useEdgeScroll(area: RefObject<HTMLElement | null>) {
  const timer = useRef<ReturnType<typeof setInterval> | null>(null)
  const stop = useCallback(() => {
    if (timer.current) clearInterval(timer.current)
    timer.current = null
  }, [])
  const follow = useCallback(
    (y: number) => {
      const speed = area.current ? edgeSpeed(area.current, y) : 0
      stop()
      if (speed !== 0) timer.current = setInterval(() => {
          if (area.current) area.current.scrollTop += speed
        }, 16)
    },
    [area, stop],
  )
  return useMemo(() => ({ follow, stop }), [follow, stop])
}
