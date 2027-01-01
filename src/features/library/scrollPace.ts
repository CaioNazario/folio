// How fast the Home scrolls (Design/specs/04-home.md, "Todos os documentos").

/** Which way a fast scroll goes; 0 while whole items can still be drawn. */
export type Fast = -1 | 0 | 1

// A scroll is fast when it moves more than this within the window. Measured with
// 5,000 documents in WebKitGTK: the fast wheel moves up to 1,600 px in 100 ms,
// and a 15 s drag of the scrollbar, from end to end, about 1,900 px. The speed
// between two events says nothing: the wheel reaches 47,000 px/s in it.
export const FAST_PX = 1700
export const WINDOW_MS = 100
// One step this long is already fast, so that a drag has plain items from its
// start (1,600 px). The wheel's longest step, after a late frame, was 990 px.
export const LEAP_PX = 1500
/** With no scroll for this long, the whole items come back. */
export const SETTLE_MS = 150

type Pace = { top: number | null; recent: { at: number; moved: number }[]; fast: Fast }

// The distance counts both ways, so that turning back stays fast; the way is the
// one of the last step. It ends below half the distance that starts it, so that
// it does not flicker.
function stepped(pace: Pace, top: number, at: number): Fast {
  const moved = top - (pace.top ?? top)
  pace.top = top
  if (moved === 0) return pace.fast
  pace.recent = [...pace.recent.filter((step) => at - step.at < WINDOW_MS), { at, moved }]
  const distance = pace.recent.reduce((sum, step) => sum + Math.abs(step.moved), 0)
  const floor = pace.fast ? FAST_PX / 2 : FAST_PX
  const far = distance > floor || Math.abs(moved) > LEAP_PX
  pace.fast = far ? (Math.sign(moved) as Fast) : 0
  return pace.fast
}

/** Told of each scroll position and its time. */
export function scrollPace() {
  const pace: Pace = { top: null, recent: [], fast: 0 }
  const step = (top: number, at: number) => stepped(pace, top, at)
  const settle = () => void Object.assign(pace, { recent: [], fast: 0 })
  /** The app put the area there: no speed, and the next step starts from it. */
  const place = (top: number) => void Object.assign(pace, { top, recent: [], fast: 0 })
  return { step, settle, place }
}
