import type { PointerEvent } from 'react'
import { MIN_RESIZE } from './tableLayout'

type ColumnResizerProps = { width: number; scale: number; onResize: (width: number) => void }

// The border of a header cell: dragging it sets the column width (in pixels
// at the current zoom; the grid keeps widths at 100%).
export function ColumnResizer({ width, scale, onResize }: ColumnResizerProps) {
  const start = (event: PointerEvent) => {
    event.preventDefault()
    const from = event.clientX
    const move = (next: globalThis.PointerEvent) => onResize(Math.max(MIN_RESIZE, (width + next.clientX - from) / scale))
    const stop = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
  }
  return <div aria-hidden="true" onPointerDown={start} className="absolute inset-y-0 right-0 z-[1] w-1.5 cursor-col-resize touch-none" />
}
