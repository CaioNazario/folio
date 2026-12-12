import { type RefObject, type UIEvent, useCallback, useLayoutEffect, useMemo, useState } from 'react'
import { FALLBACK_VIEWPORT, type Range } from './tableLayout'
import { visibleColumns } from './visibleColumns'

type Viewport = { left: number; width: number }

type Geometry = { offsets: number[]; numberWidth: number }

// The columns under the viewport are the ones after the fixed row numbers.
const rangeOf = ({ offsets, numberWidth }: Geometry, { left, width }: Viewport) => visibleColumns(offsets, left, width - numberWidth)

const sameRange = (a: Range, b: Range) => a.first === b.first && a.last === b.last

// The width of the element, kept up to date as the stage resizes.
function useViewportWidth(ref: RefObject<HTMLElement | null>, set: (width: number) => void) {
  useLayoutEffect(() => {
    const node = ref.current
    if (!node || typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(() => set(node.clientWidth || FALLBACK_VIEWPORT))
    observer.observe(node)
    return () => observer.disconnect()
  }, [ref, set])
}

// The viewport state changes only when the range does, so most scroll events
// cost nothing.
function useViewport(geometry: Geometry) {
  const [viewport, setViewport] = useState<Viewport>({ left: 0, width: FALLBACK_VIEWPORT })
  const move = (next: Viewport) => setViewport((previous) => (sameRange(rangeOf(geometry, previous), rangeOf(geometry, next)) ? previous : next))
  const resize = useCallback((width: number) => setViewport((previous) => ({ ...previous, width })), [])
  return { viewport, move, resize }
}

// The columns to keep in the DOM (`last` exclusive), moved by the horizontal scroll.
export function useColumnWindow(ref: RefObject<HTMLElement | null>, offsets: number[], numberWidth: number) {
  const geometry = useMemo(() => ({ offsets, numberWidth }), [offsets, numberWidth])
  const { viewport, move, resize } = useViewport(geometry)
  useViewportWidth(ref, resize)
  const range = useMemo(() => rangeOf(geometry, viewport), [geometry, viewport])
  const onScroll = ({ currentTarget }: UIEvent<HTMLElement>) => move({ left: currentTarget.scrollLeft, width: currentTarget.clientWidth || FALLBACK_VIEWPORT })
  return { range, onScroll }
}
