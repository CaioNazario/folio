import { type RefObject, useEffect, useRef } from 'react'
import type { Point } from './imageLayout'
import { fromCenter } from './pointer'

const SAME_SPOT_PX = 24
const TAP_MOVE_PX = 6
const DOUBLE_TAP_MS = 300

type Tap = { at: number; x: number; y: number }

const apart = (a: Tap, b: Tap) => Math.hypot(a.x - b.x, a.y - b.y)

const tapOf = (event: PointerEvent): Tap => ({
  at: event.timeStamp,
  x: event.clientX,
  y: event.clientY,
})

const isDouble = (last: Tap | null, tap: Tap) => last !== null && tap.at - last.at < DOUBLE_TAP_MS && apart(last, tap) < SAME_SPOT_PX

// Remembers the press and the last tap: `up` reports a tap that doubles the
// previous one.
function tapTracker(onDouble: (tap: Tap) => void) {
  let down: Tap | null = null
  let last: Tap | null = null
  return {
    down: (event: PointerEvent) => {
      down = event.button === 0 && event.isPrimary ? tapOf(event) : null
    },
    up: (event: PointerEvent) => {
      const tap = tapOf(event)
      if (!down || apart(down, tap) > TAP_MOVE_PX) return
      const double = isDouble(last, tap)
      last = double ? null : tap
      if (double) onDouble(tap)
    },
  }
}

function subscribe(node: HTMLElement, onDouble: (point: Point) => void): () => void {
  const tracker = tapTracker((tap) => onDouble(fromCenter({ clientX: tap.x, clientY: tap.y }, node)))
  node.addEventListener('pointerdown', tracker.down)
  node.addEventListener('pointerup', tracker.up)
  return () => {
    node.removeEventListener('pointerdown', tracker.down)
    node.removeEventListener('pointerup', tracker.up)
  }
}

// A double click or double tap on `area`, from the pointer events so a mouse
// and a finger take one path (touch sends no reliable double click): two
// presses, each without moving, close in time and place.
export function useDoubleTap(area: RefObject<HTMLElement | null>, onDoubleTap: (point: Point) => void) {
  const latest = useRef(onDoubleTap)
  useEffect(() => {
    latest.current = onDoubleTap
  })
  useEffect(() => {
    const node = area.current
    return node ? subscribe(node, (point) => latest.current(point)) : undefined
  }, [area])
}
