import { flushSync } from 'react-dom'
import { wasPlaced, wasTold } from './placedScroll'
import { type Fast, SETTLE_MS, scrollPace } from './scrollPace'

type Draw = (fast: Fast) => void

// Draws a scroll of the reader, and again at the stop that ends a fast one,
// which no event tells of.
function untilSettled(draw: Draw) {
  let settling: ReturnType<typeof setTimeout> | undefined
  const stop = () => clearTimeout(settling)
  const show = (fast: Fast, settle: () => void) => {
    stop()
    if (!fast) return draw(fast)
    settling = setTimeout(settle, SETTLE_MS)
    // Drawn before the frame is painted, or the frame shows no items.
    flushSync(() => draw(fast))
  }
  return { show, stop }
}

// Draws the view as the area scrolls, and at what speed. `update` also serves a
// resize, and a scroll to where the app put the area, which has no speed.
export function followScroll(area: HTMLElement, draw: Draw) {
  const pace = scrollPace()
  const drawing = untilSettled(draw)
  let seen = area.scrollTop
  const step = () => pace.step(seen, performance.now())
  const settle = () => (pace.settle(), draw(0))
  const put = () => (drawing.stop(), pace.place(seen), draw(0))
  const update = (event?: unknown) => {
    // Told of no move: only a measure. What the reader moved is left for its event.
    if (wasTold(event) && !wasPlaced(event)) return draw(step())
    const moved = area.scrollTop !== seen
    seen = area.scrollTop
    if (!moved) return draw(step())
    if (wasPlaced(event)) return put()
    drawing.show(step(), settle)
  }
  return { update, stop: drawing.stop }
}
