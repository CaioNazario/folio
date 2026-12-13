import { type RefObject, useEffect, useRef, useState } from 'react'
import type { Drawer } from '@/components/ui/drawer-context'
import { EDGE_ZONE, abandonsDrag, claimsDrag, drawerWidth, panelOffset, settlesOpen } from './drawerSwipe'

type Gesture = { x: number; y: number; open: boolean; claimed: boolean; lastX: number; lastTime: number; speed: number }
type Track = { gesture: RefObject<Gesture | null>; drawer: Drawer; setOffset: (offset: number | null) => void }

function begin(event: TouchEvent, drawer: Drawer): Gesture | null {
  const touch = event.touches[0]
  if (event.touches.length !== 1 || (!drawer.open && touch.clientX > EDGE_ZONE)) return null
  return { x: touch.clientX, y: touch.clientY, open: drawer.open, claimed: false, lastX: touch.clientX, lastTime: event.timeStamp, speed: 0 }
}

// Follows the finger once the drag is the drawer's, and hides the touch from
// the views below (an EPUB would turn the page).
function follow({ gesture, setOffset }: Track, event: TouchEvent) {
  const g = gesture.current
  const touch = event.touches[0]
  if (!g || !touch) return
  const dx = touch.clientX - g.x
  if (!g.claimed && abandonsDrag(dx, touch.clientY - g.y)) gesture.current = null
  g.claimed ||= claimsDrag(dx, touch.clientY - g.y, g.open)
  if (!g.claimed) return
  event.stopPropagation()
  g.speed = (touch.clientX - g.lastX) / Math.max(1, event.timeStamp - g.lastTime)
  Object.assign(g, { lastX: touch.clientX, lastTime: event.timeStamp })
  setOffset(panelOffset(dx, drawerWidth(window.innerWidth), g.open))
}

function release({ gesture, drawer, setOffset }: Track, event: TouchEvent) {
  const g = gesture.current
  gesture.current = null
  if (!g?.claimed) return
  event.stopPropagation()
  const width = drawerWidth(window.innerWidth)
  const offset = panelOffset(g.lastX - g.x, width, g.open)
  setOffset(null)
  if (event.type === 'touchend' && settlesOpen(offset, width, g.speed)) drawer.show()
  else if (event.type === 'touchend') drawer.close()
}

// The drawer follows a finger (Design/specs/12-android.md, "Gaveta"): from
// near the left edge to open it, over it or the scrim to close it. Returns the
// panel offset while a drag is under way, null otherwise.
export function useDrawerSwipe(drawer: Drawer): number | null {
  const [offset, setOffset] = useState<number | null>(null)
  const gesture = useRef<Gesture | null>(null)
  useEffect(() => {
    if (!drawer.enabled) return
    const track: Track = { gesture, drawer, setOffset }
    const handlers: [string, (event: TouchEvent) => void][] = [
      ['touchstart', (event) => (gesture.current = begin(event, drawer))],
      ['touchmove', (event) => follow(track, event)],
      ['touchend', (event) => release(track, event)],
      ['touchcancel', (event) => release(track, event)],
    ]
    handlers.forEach(([type, handler]) => window.addEventListener(type as 'touchstart', handler, { capture: true, passive: true }))
    return () => handlers.forEach(([type, handler]) => window.removeEventListener(type as 'touchstart', handler, { capture: true }))
  }, [drawer])
  return offset
}
