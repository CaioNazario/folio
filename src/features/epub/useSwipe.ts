import { type TouchEvent, useRef } from 'react'
import { isAndroid } from '@/lib/platform'

const MIN_DISTANCE = 50
type Point = { x: number; y: number }
type Turn = (move: 'next' | 'previous') => void

const pointOf = ({ clientX, clientY }: { clientX: number; clientY: number }): Point => ({ x: clientX, y: clientY })

// A mostly horizontal drag of one finger: left turns forward, right turns back.
export function swipeOf(from: Point, to: Point): 'next' | 'previous' | null {
  const dx = to.x - from.x
  if (Math.abs(dx) < MIN_DISTANCE || Math.abs(dx) < 2 * Math.abs(to.y - from.y)) return null
  return dx < 0 ? 'next' : 'previous'
}

// Sliding a finger sideways turns the page on Android (Design/specs/17-epub.md,
// "Atalhos"); two fingers are a pinch, and elsewhere there are no touches to read.
export function useSwipe(turn: Turn, enabled: boolean) {
  const start = useRef<Point | null>(null)
  if (!enabled || !isAndroid()) return {}
  return {
    onTouchStart: (event: TouchEvent) => {
      start.current = event.touches.length === 1 ? pointOf(event.touches[0]) : null
    },
    onTouchEnd: (event: TouchEvent) => {
      const from = start.current
      start.current = null
      const move = from && event.touches.length === 0 && event.changedTouches[0] ? swipeOf(from, pointOf(event.changedTouches[0])) : null
      if (move) turn(move)
    },
  }
}
