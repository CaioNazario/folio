import { type RefObject, type UIEvent, useCallback, useLayoutEffect, useRef, useState } from 'react'
import { fitStageEnd } from '@/features/document/useOverflows'
import { FALLBACK_VIEWPORT } from './tableLayout'
import { type ScrollGeometry, isScaled, lastTopRow, rowAtScroll, scrollForRow, spacerHeight } from './scrollMapping'

// The height of the element and the room of the floating buttons at its end,
// kept up to date as the stage resizes.
function useViewport(ref: RefObject<HTMLElement | null>) {
  const [viewport, setViewport] = useState({ height: FALLBACK_VIEWPORT, room: 0 })
  useLayoutEffect(() => {
    const node = ref.current
    if (!node || typeof ResizeObserver === 'undefined') return
    const room = () => node.querySelector<HTMLElement>(':scope > [data-stage-end]')?.offsetHeight ?? 0
    const observer = new ResizeObserver(() => setViewport({ height: node.clientHeight || FALLBACK_VIEWPORT, room: room() }))
    observer.observe(node)
    const end = node.querySelector(':scope > [data-stage-end]')
    if (end) observer.observe(end) // it shows once the rows are there
    return () => observer.disconnect()
  }, [ref])
  return viewport
}

// In the proportional scroll the last row is where the mapping ends, so it
// ends above the buttons; in real pixels the room after the rows does that.
function geometryOf(total: number, rowHeight: number, { height, room }: { height: number; room: number }): ScrollGeometry {
  const whole = { total, rowHeight, viewportHeight: height }
  return isScaled(whole) ? { ...whole, viewportHeight: height - room } : whole
}

type MoveTo = (row: number) => boolean

// Scrolls so that a row is at the top. In the proportional scroll the pixel
// cannot say the row back, so the row is kept and the scroll event the move
// causes is skipped (`expectedRef`). False when there is no element yet.
function useMoveTo(ref: RefObject<HTMLElement | null>, geometry: ScrollGeometry, setTopRow: (row: number) => void) {
  const expectedRef = useRef<number | null>(null)
  const moveTo: MoveTo = (row) => {
    const node = ref.current
    if (!node) return false
    fitStageEnd(node) // the rows may have just arrived
    node.scrollTop = scrollForRow(row, geometry)
    if (!isScaled(geometry)) return true
    expectedRef.current = node.scrollTop
    setTopRow(Math.min(row, lastTopRow(geometry)))
    return true
  }
  return { moveTo, expectedRef }
}

// Scrolls to the saved row once the counting has reached it, or to the last
// row if the file ended before it. The reader scrolling first cancels it.
function usePendingRow(moveTo: MoveTo, startRow: number, total: number, complete: boolean) {
  const pending = useRef<number | null>(startRow > 0 ? startRow : null)
  useLayoutEffect(() => {
    const target = pending.current
    const reached = target !== null && (target < total || complete)
    if (target === null || !reached || !moveTo(Math.min(target, Math.max(0, total - 1)))) return
    pending.current = null
    // Only the count moves the saved row.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [total, complete])
  return useCallback(() => {
    pending.current = null
  }, [])
}

// The same row stays at the top when a zoom step changes the row height and,
// in the proportional scroll, when the total or the stage size change.
function useKeepTopRow(moveTo: MoveTo, topRow: number, geometry: ScrollGeometry) {
  const previous = useRef(geometry.rowHeight)
  const scaled = isScaled(geometry)
  useLayoutEffect(() => {
    const zoomed = previous.current !== geometry.rowHeight
    previous.current = geometry.rowHeight
    if (zoomed || scaled) moveTo(topRow)
    // Only these move the scroll.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [geometry.rowHeight, geometry.total, geometry.viewportHeight, scaled])
}

type Scroll = { rowHeight: number; startRow: number; total: number; complete: boolean; onTop: (row: number) => void }

// The scroll state of the grid: the row at the top (reported as it changes),
// how many rows fit, and whether the scroll is proportional.
export function useGridScroll(ref: RefObject<HTMLElement | null>, { rowHeight, startRow, total, complete, onTop }: Scroll) {
  const [topRow, setTopRow] = useState(startRow)
  const viewport = useViewport(ref)
  const geometry = geometryOf(total, rowHeight, viewport)
  const { moveTo, expectedRef } = useMoveTo(ref, geometry, setTopRow)
  const cancelPending = usePendingRow(moveTo, startRow, total, complete)
  useKeepTopRow(moveTo, topRow, geometry)
  const onScroll = (event: UIEvent<HTMLElement>) => {
    const { scrollTop } = event.currentTarget
    if (expectedRef.current !== null && Math.abs(scrollTop - expectedRef.current) < 1) return
    expectedRef.current = null
    const row = rowAtScroll(scrollTop, geometry)
    if (row === topRow) return
    setTopRow(row)
    onTop(row)
  }
  const viewportRows = Math.ceil(viewport.height / rowHeight)
  return { topRow, viewportRows, scaled: isScaled(geometry), spacer: spacerHeight(geometry), onScroll, cancelPending }
}
