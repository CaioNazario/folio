import { type RefObject, type UIEvent, useCallback, useLayoutEffect, useRef, useState } from 'react'
import { FALLBACK_VIEWPORT } from './tableLayout'

// The rows that fit the element, kept up to date as the stage resizes.
function useViewportRows(ref: RefObject<HTMLElement | null>, rowHeight: number): number {
  const [height, setHeight] = useState(FALLBACK_VIEWPORT)
  useLayoutEffect(() => {
    const node = ref.current
    if (!node || typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(() => setHeight(node.clientHeight || FALLBACK_VIEWPORT))
    observer.observe(node)
    return () => observer.disconnect()
  }, [ref])
  return Math.ceil(height / rowHeight)
}

// Scrolls to the saved row once the counting has reached it, or to the last
// row if the file ended before it. The reader scrolling first cancels it.
function usePendingRow(ref: RefObject<HTMLElement | null>, rowHeight: number, startRow: number, total: number, complete: boolean) {
  const pending = useRef<number | null>(startRow > 0 ? startRow : null)
  useLayoutEffect(() => {
    const target = pending.current
    const reached = target !== null && (target < total || complete)
    if (!ref.current || target === null || !reached) return
    ref.current.scrollTop = Math.min(target, Math.max(0, total - 1)) * rowHeight
    pending.current = null
  }, [ref, rowHeight, total, complete])
  return useCallback(() => {
    pending.current = null
  }, [])
}

// A zoom step changes the row height: the same row stays at the top.
function useKeepTopRow(ref: RefObject<HTMLElement | null>, rowHeight: number, topRow: number) {
  const previous = useRef(rowHeight)
  useLayoutEffect(() => {
    if (previous.current === rowHeight || !ref.current) return
    previous.current = rowHeight
    ref.current.scrollTop = topRow * rowHeight
    // Only a new row height moves the scroll.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ref, rowHeight])
}

type Scroll = { rowHeight: number; startRow: number; total: number; complete: boolean; onTop: (row: number) => void }

// The scroll state of the grid: the row at the top (reported as it changes)
// and how many rows fit.
export function useGridScroll(ref: RefObject<HTMLElement | null>, { rowHeight, startRow, total, complete, onTop }: Scroll) {
  const [topRow, setTopRow] = useState(startRow)
  const viewportRows = useViewportRows(ref, rowHeight)
  const cancelPending = usePendingRow(ref, rowHeight, startRow, total, complete)
  useKeepTopRow(ref, rowHeight, topRow)
  const onScroll = (event: UIEvent<HTMLElement>) => {
    const row = Math.floor(event.currentTarget.scrollTop / rowHeight)
    if (row === topRow) return
    setTopRow(row)
    onTop(row)
  }
  return { topRow, viewportRows, onScroll, cancelPending }
}
