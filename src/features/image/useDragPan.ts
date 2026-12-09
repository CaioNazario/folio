import { type PointerEvent, useState } from 'react'
import type { Point } from './imageLayout'

type Start = { from: Point; pan: Point }

const at = (event: PointerEvent): Point => ({ x: event.clientX, y: event.clientY })

const dragged = ({ from, pan }: Start, to: Point): Point => ({ x: pan.x + to.x - from.x, y: pan.y + to.y - from.y })

// Dragging with the mouse or one finger moves an image larger than its box
// (Design/specs/16-imagem.md, "Arrastar"); `enabled` is false when it fits.
export function useDragPan(pan: Point, setPan: (pan: Point) => void, enabled: boolean) {
  const [start, setStart] = useState<Start | null>(null)
  const end = () => setStart(null)
  const onPointerDown = (event: PointerEvent) => {
    if (!enabled || event.button !== 0 || !event.isPrimary) return
    event.currentTarget.setPointerCapture?.(event.pointerId)
    setStart({ from: at(event), pan })
  }
  const onPointerMove = (event: PointerEvent) => {
    if (start) setPan(dragged(start, at(event)))
  }
  return { dragging: start !== null, handlers: { onPointerDown, onPointerMove, onPointerUp: end, onPointerCancel: end } }
}
