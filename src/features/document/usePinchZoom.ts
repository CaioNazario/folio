import { type RefObject, useEffect, useRef } from 'react'
import { pinchZoom } from './zoom'

type Point = { clientX: number; clientY: number }
type Zoomer = { zoom: number; onZoom: (zoom: number) => void }

const spread = (touches: TouchList) => {
  const [a, b]: Point[] = [touches[0], touches[1]]
  return Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY)
}

// The touch handlers of a pinch: the spread and zoom when two fingers land,
// then a zoom for each move, until a finger lifts.
function pinchHandlers(latest: RefObject<Zoomer>) {
  let start: { spread: number; zoom: number } | null = null
  const onStart = (event: TouchEvent) => {
    const distance = event.touches.length === 2 ? spread(event.touches) : 0
    start = distance > 0 ? { spread: distance, zoom: latest.current.zoom } : null
  }
  const onMove = (event: TouchEvent) => {
    if (!start || event.touches.length !== 2) return
    event.preventDefault()
    const next = pinchZoom(start.zoom, spread(event.touches) / start.spread)
    if (next !== latest.current.zoom) latest.current.onZoom(next)
  }
  const onEnd = (event: TouchEvent) => {
    if (event.touches.length < 2) start = null
  }
  return { onStart, onMove, onEnd }
}

function listen(node: HTMLElement, { onStart, onMove, onEnd }: ReturnType<typeof pinchHandlers>) {
  node.addEventListener('touchstart', onStart, { passive: true })
  node.addEventListener('touchmove', onMove, { passive: false })
  node.addEventListener('touchend', onEnd)
  node.addEventListener('touchcancel', onEnd)
  return () => {
    node.removeEventListener('touchstart', onStart)
    node.removeEventListener('touchmove', onMove)
    node.removeEventListener('touchend', onEnd)
    node.removeEventListener('touchcancel', onEnd)
  }
}

// Two fingers on `area` set the reader's zoom, within its limits
// (Design/specs/12-android.md, "Visualização de documento"). The area's
// touch-action keeps the webview from scaling the whole interface.
export function usePinchZoom(area: RefObject<HTMLElement | null>, zoom: number, onZoom: (zoom: number) => void) {
  const latest = useRef<Zoomer>({ zoom, onZoom })
  useEffect(() => {
    latest.current = { zoom, onZoom }
  })
  useEffect(() => {
    const node = area.current
    return node ? listen(node, pinchHandlers(latest)) : undefined
  }, [area])
}
