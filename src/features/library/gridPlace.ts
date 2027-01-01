import type { GridMetrics } from './gridMetrics'

// Where the reader is in the grid, in documents as much as in pixels: a new
// width changes which document each pixel shows.
type Anchor = { index: number; ratio: number }

/** `layout` names the columns, row height and start of the grid that `top` was measured with. */
export type KeptPlace = { top: number; layout: string; anchor: Anchor | null }

export const NEW_PLACE: KeptPlace = { top: 0, layout: '', anchor: null }

/** The first document in sight, `gridTop` pixels into the grid; null above it. */
export function anchorAt(gridTop: number, { columns, pitch, rowHeight }: GridMetrics): Anchor | null {
  if (gridTop <= 0) return null
  const row = Math.floor(gridTop / pitch)
  const within = gridTop - row * pitch
  // Only the gap below the row is left of it: the next one is the first.
  if (within >= rowHeight) return { index: (row + 1) * columns, ratio: 0 }
  return { index: row * columns, ratio: within / pitch }
}

const anchorTop = ({ index, ratio }: Anchor, { columns, pitch }: GridMetrics) => (Math.floor(index / columns) + ratio) * pitch

const gridTopOf = (area: Element, grid: Element) => area.getBoundingClientRect().top - grid.getBoundingClientRect().top

// Where the area goes for the grid as it is now: the same document when the
// layout changed, else the same pixels on coming back, else nowhere.
function wantedTop(area: Element, grid: HTMLElement, kept: KeptPlace, metrics: GridMetrics, mounting: boolean) {
  const changed = kept.layout !== layoutOf(grid, metrics)
  if (changed && kept.anchor) return area.scrollTop - gridTopOf(area, grid) + anchorTop(kept.anchor, metrics)
  return mounting ? kept.top : null
}

// Where the grid starts counts too: what stands above it may grow.
export const layoutOf = (grid: HTMLElement, { columns, pitch }: GridMetrics) => `${columns}:${pitch}:${grid.offsetTop}`

/** Puts the area in its place and returns what to keep. */
export function place(area: Element, grid: HTMLElement, kept: KeptPlace, metrics: GridMetrics, mounting: boolean): KeptPlace {
  const top = wantedTop(area, grid, kept, metrics, mounting)
  if (top !== null) area.scrollTop = top
  return { ...kept, top: area.scrollTop, layout: layoutOf(grid, metrics) }
}

// A scroll to where the area was put is not the reader's: the anchor stays, so
// that going back to a width goes back to the same rows.
export function scrolled(area: Element, grid: Element, kept: KeptPlace, metrics: GridMetrics): KeptPlace {
  if (Math.abs(area.scrollTop - kept.top) < 1) return kept
  return { ...kept, top: area.scrollTop, anchor: anchorAt(gridTopOf(area, grid), metrics) }
}
