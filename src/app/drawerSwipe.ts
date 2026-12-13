// Pure rules of the drawer swipe (Design/specs/12-android.md, "Gaveta").

/** How far from the left edge, in px, a swipe that opens the drawer may start. */
export const EDGE_ZONE = 48
const CLAIM_DISTANCE = 10
const FLING_SPEED = 0.5

// The panel width of the CSS, w-[min(320px,85vw)].
export function drawerWidth(viewport: number): number {
  return Math.min(320, viewport * 0.85)
}

// A drag becomes the drawer's once it moves 10px toward its open or closed
// side, mostly sideways.
export function claimsDrag(dx: number, dy: number, open: boolean): boolean {
  const toward = open ? -dx : dx
  return toward > CLAIM_DISTANCE && Math.abs(dx) > 2 * Math.abs(dy)
}

// A drag that starts mostly vertical is a scroll, and never the drawer's.
export function abandonsDrag(dx: number, dy: number): boolean {
  return Math.abs(dy) > CLAIM_DISTANCE && Math.abs(dy) >= Math.abs(dx)
}

// Where the panel sits under the finger: 0 open, -width closed.
export function panelOffset(dx: number, width: number, open: boolean): number {
  const base = open ? 0 : -width
  return Math.min(0, Math.max(-width, base + dx))
}

// On release, a quick flick goes its way; otherwise the nearer side wins.
export function settlesOpen(offset: number, width: number, speed: number): boolean {
  if (Math.abs(speed) > FLING_SPEED) return speed > 0
  return offset > -width / 2
}
