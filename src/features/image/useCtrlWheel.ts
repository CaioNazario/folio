import { type RefObject, useEffect, useRef } from 'react'
import type { Point } from './imageLayout'
import { fromCenter } from './pointer'

type OnStep = (direction: 1 | -1, point: Point) => void

// `Ctrl` + wheel over `area`, as a zoom step at the pointer. The listener is
// native because React's wheel listener is passive and cannot stop the page
// zoom.
export function useCtrlWheel(area: RefObject<HTMLElement | null>, onStep: OnStep) {
  const latest = useRef(onStep)
  useEffect(() => {
    latest.current = onStep
  })
  useEffect(() => {
    const node = area.current
    if (!node) return
    const onWheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return
      event.preventDefault()
      latest.current(event.deltaY < 0 ? 1 : -1, fromCenter(event, node))
    }
    node.addEventListener('wheel', onWheel, { passive: false })
    return () => node.removeEventListener('wheel', onWheel)
  }, [area])
}
