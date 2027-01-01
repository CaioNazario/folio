// Lets an update of the library wait for the reader to stop scrolling
// (Design/specs/04-home.md, "Todos os documentos").
import { wasPlaced, wasTold } from './placedScroll'

/** Longer than the gap between two notches of a wheel turned at leisure. */
export const STILL_MS = 250
// A scroll without a pause this long is rare, and one update every 10 s is not
// felt as a stall, while the list never gets much older than that.
export const MAX_WAIT_MS = 10_000

const sleep = (ms: number) => new Promise((done) => setTimeout(done, ms))

async function sleepUntil(time: () => number) {
  for (let left = time() - performance.now(); left > 0; left = time() - performance.now()) await sleep(left)
}

// Each scroll of the Home; the event does not bubble, so it is captured.
function listen(moved: () => void) {
  // Where the app put the area: the browser tells of that scroll again, later.
  let placed: number | null = null
  const heard = (event: Event) => {
    const { target } = event
    if (!(target instanceof Element) || !target.hasAttribute('data-scroller')) return
    if (wasPlaced(event)) placed = target.scrollTop
    // What the app tells is never the reader, and neither is the browser
    // repeating where the app put the area.
    if (wasTold(event) || target.scrollTop === placed) return
    placed = null
    moved()
  }
  document.addEventListener('scroll', heard, { capture: true, passive: true })
  return () => document.removeEventListener('scroll', heard, { capture: true })
}

export function scrollStillness() {
  let movedAt = -Infinity
  const moved = () => {
    movedAt = performance.now()
  }
  /**
   * Resolves once the scroll stands still, or at `deadline`. Null when there is
   * nothing to wait for, so that nothing is put off.
   */
  const still = (deadline: number) => {
    const until = () => Math.min(movedAt + STILL_MS, deadline)
    return until() > performance.now() ? sleepUntil(until) : null
  }
  return { moved, still, watch: () => listen(moved) }
}

export type ScrollStillness = ReturnType<typeof scrollStillness>
