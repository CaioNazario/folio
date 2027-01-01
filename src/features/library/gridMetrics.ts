// The sizes of the grid (Design/v9/specs/telas/biblioteca.md): columns of at
// least 146px fill the width, 28px apart in height and 22px in width.
const MIN_COLUMN = 146
const COLUMN_GAP = 22
const ROW_GAP = 28
// Below the 2:3 cover: its 10px margin, the title and two lines of 18.2px.
const TEXT_HEIGHT = 10 + 21 + 18.2 + 18.2
const OVERSCAN_ROWS = 2

// A row of the list, its line included (Design/v9/specs/telas/biblioteca-lista.md).
// Rows are short, so more of them are drawn ahead of a scroll.
const LIST_ROW = 71
const LIST_OVERSCAN_ROWS = 6

export type GridMetrics = { columns: number; columnWidth: number; rowHeight: number; pitch: number; height: number; overscan: number }

export function gridMetrics(width: number, count: number): GridMetrics {
  const columns = Math.max(1, Math.floor((width + COLUMN_GAP) / (MIN_COLUMN + COLUMN_GAP)))
  const columnWidth = (width - (columns - 1) * COLUMN_GAP) / columns
  const rowHeight = columnWidth * 1.5 + TEXT_HEIGHT
  const pitch = rowHeight + ROW_GAP
  const height = Math.max(0, Math.ceil(count / columns) * pitch - ROW_GAP)
  return { columns, columnWidth, rowHeight, pitch, height, overscan: OVERSCAN_ROWS }
}

/** The list is a grid of one column and rows of a fixed height. */
export function listMetrics(width: number, count: number): GridMetrics {
  return { columns: 1, columnWidth: width, rowHeight: LIST_ROW, pitch: LIST_ROW, height: count * LIST_ROW, overscan: LIST_OVERSCAN_ROWS }
}

/** Where item `index` sits in the grid. */
export function itemPlace(index: number, { columns, columnWidth, pitch }: GridMetrics) {
  const left = (index % columns) * (columnWidth + COLUMN_GAP)
  return { top: Math.floor(index / columns) * pitch, left, width: columnWidth }
}

const focusedIndexes = (focused: number, count: number) => (focused < 0 ? [] : [focused - 1, focused, focused + 1].filter((i) => i >= 0 && i < count))

/**
 * The indexes to draw: those of the rows near the view, which starts `top`
 * pixels into the grid, plus the focused item and its neighbours, so that
 * scrolling away never drops the keyboard focus.
 */
export function shownIndexes(top: number, viewport: number, metrics: GridMetrics, count: number, focused: number): number[] {
  const { columns, pitch, overscan } = metrics
  const first = Math.max(0, Math.floor(top / pitch) - overscan) * columns
  const end = Math.max(0, Math.ceil((top + viewport) / pitch) + overscan) * columns
  const shown = new Set<number>()
  for (let index = first; index < Math.min(end, count); index++) shown.add(index)
  focusedIndexes(focused, count).forEach((i) => shown.add(i))
  return [...shown].sort((a, b) => a - b)
}

// Screens drawn ahead of a fast scroll: plain items cost little.
const AHEAD_SCREENS = 1

type Sight = { top: number; viewport: number; fast: number }

/**
 * What to draw: whole items for the rows near the view. In a fast scroll, only
 * the focused item and its neighbours stay whole, and the rows near the view
 * and ahead of it are plain.
 */
export function drawnIndexes({ top, viewport, fast }: Sight, metrics: GridMetrics, count: number, focused: number) {
  if (!fast) return { whole: shownIndexes(top, viewport, metrics, count, focused), plain: [] }
  const ahead = viewport * AHEAD_SCREENS
  const whole = focusedIndexes(focused, count)
  const near = shownIndexes(fast < 0 ? top - ahead : top, viewport + ahead, metrics, count, -1)
  return { whole, plain: near.filter((index) => !whole.includes(index)) }
}
