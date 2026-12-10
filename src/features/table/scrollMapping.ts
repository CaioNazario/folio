// Mapping between the scroll position and the row at the top of the grid
// (Design/specs/15-tabela.md, "Rolagem virtual"). Up to a safe height the
// scroll is in real pixels; above it the spacer stops growing and the scroll
// becomes proportional to the rows.

/**
 * The tallest spacer the grid creates. WebKitGTK does not render elements
 * taller than about 33 million px; this stays well below that limit.
 */
export const MAX_SPACER_HEIGHT = 15_000_000

export type ScrollGeometry = { total: number; rowHeight: number; viewportHeight: number }

// The header counts as one more row.
const contentHeight = ({ total, rowHeight }: ScrollGeometry) => (total + 1) * rowHeight

export const isScaled = (geometry: ScrollGeometry) => contentHeight(geometry) > MAX_SPACER_HEIGHT

export const spacerHeight = (geometry: ScrollGeometry) => Math.min(contentHeight(geometry), MAX_SPACER_HEIGHT)

/** Data rows that fit under the header. */
export const visibleRows = ({ rowHeight, viewportHeight }: ScrollGeometry) => Math.max(1, Math.floor(viewportHeight / rowHeight) - 1)

const scrollRange = (geometry: ScrollGeometry) => Math.max(1, spacerHeight(geometry) - geometry.viewportHeight)

/** The highest top row: the one that leaves the last row at the bottom. */
export const lastTopRow = (geometry: ScrollGeometry) => Math.max(0, geometry.total - visibleRows(geometry))

/** The row at the top for a scroll position. */
export function rowAtScroll(scrollTop: number, geometry: ScrollGeometry): number {
  if (!isScaled(geometry)) return Math.floor(scrollTop / geometry.rowHeight)
  const last = lastTopRow(geometry)
  const range = scrollRange(geometry)
  // A pixel short of the end is the end: the scrollbar may stop there.
  if (scrollTop >= range - 1) return last
  return Math.min(last, Math.floor((Math.max(0, scrollTop) / range) * last))
}

/** The scroll position that puts a row at the top. */
export function scrollForRow(row: number, geometry: ScrollGeometry): number {
  if (!isScaled(geometry)) return row * geometry.rowHeight
  const last = lastTopRow(geometry)
  if (last === 0) return 0
  return Math.round((Math.min(row, last) / last) * scrollRange(geometry))
}
