import { type WheelEvent, useRef } from 'react'

/** Sideways travel, in px, that turns the page. */
export const TURN_DISTANCE = 60
/** A pause this long between wheel events ends the gesture. */
export const GESTURE_GAP_MS = 250

type Turn = (move: 'next' | 'previous') => void
type Gesture = { dx: number; last: number; turned: boolean }

// Adds a wheel event to the gesture and says whether it turns the page: one
// turn per gesture, mostly sideways, once it travels far enough.
export function wheelTurn(gesture: Gesture, event: { deltaX: number; deltaY: number; timeStamp: number }): 'next' | 'previous' | null {
  if (event.timeStamp - gesture.last > GESTURE_GAP_MS) Object.assign(gesture, { dx: 0, turned: false })
  gesture.last = event.timeStamp
  if (gesture.turned || Math.abs(event.deltaX) <= Math.abs(event.deltaY)) return null
  gesture.dx += event.deltaX
  if (Math.abs(gesture.dx) < TURN_DISTANCE) return null
  gesture.turned = true
  return gesture.dx > 0 ? 'next' : 'previous'
}

// Two fingers sideways on a touchpad turn the page (Design/specs/17-epub.md,
// "Atalhos"): to the left goes forward, to the right goes back.
export function useWheelTurn(turn: Turn, enabled: boolean) {
  const gesture = useRef<Gesture>({ dx: 0, last: -Infinity, turned: false })
  if (!enabled) return {}
  return {
    onWheel: (event: WheelEvent) => {
      const move = wheelTurn(gesture.current, event)
      if (move) turn(move)
    },
  }
}
