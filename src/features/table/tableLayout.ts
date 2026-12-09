import type { TableCell } from '@/lib/bindings/TableCell'

// Geometry of the virtual grid (Design/specs/15-tabela.md, "Palco").

/** Rows asked from the core in one request (the core accepts up to 500). */
export const CHUNK = 200
/** Chunks kept in memory; the farthest from the screen go first. */
export const MAX_CHUNKS = 40
export const ROW_HEIGHT = 28
export const DRAWER_ROW_HEIGHT = 44
export const NUMBER_WIDTH = 72
const MIN_COLUMN = 64
const MAX_COLUMN = 320
const DEFAULT_COLUMN = 120
/** Rows whose text sets the column width. */
const SAMPLE_ROWS = 200
const CHAR_WIDTH = 7.2
const CELL_PADDING = 20
/** Used while the element has no layout yet (first render, tests). */
export const FALLBACK_VIEWPORT = 600

export type Range = { first: number; last: number }

export const rowHeight = (zoom: number, drawer: boolean) => Math.round(((drawer ? DRAWER_ROW_HEIGHT : ROW_HEIGHT) * zoom) / 100)

// The rows to keep in the DOM and to load: the ones on screen with a screen
// of margin before and after. `last` is exclusive.
export function renderRange(topRow: number, viewportRows: number, total: number): Range {
  const first = Math.max(0, topRow - viewportRows)
  return { first, last: Math.min(total, topRow + viewportRows * 2) }
}

export const chunkOf = (row: number) => Math.floor(row / CHUNK)

export function chunksIn({ first, last }: Range): number[] {
  if (last <= first) return []
  const chunks: number[] = []
  for (let chunk = chunkOf(first); chunk <= chunkOf(last - 1); chunk++) chunks.push(chunk)
  return chunks
}

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value))

// The width of each column at 100%: the longest text of the first rows.
export function columnWidths(names: string[], rows: TableCell[][]): number[] {
  const sample = rows.slice(0, SAMPLE_ROWS)
  return names.map((name, column) => {
    const longest = sample.reduce((max, row) => Math.max(max, row[column]?.text.length ?? 0), name.length)
    return clamp(longest * CHAR_WIDTH + CELL_PADDING, MIN_COLUMN, MAX_COLUMN)
  })
}

export const widthAt = (widths: number[], column: number) => widths[column] ?? DEFAULT_COLUMN

// Where the top row goes when the header toggles: the line at the top stays
// the same while the first line leaves or joins the data rows. At the very
// top it stays there, so the first line is seen.
export function rowAfterHeaderChange(topRow: number, hasHeader: boolean): number {
  if (topRow === 0) return 0
  return Math.max(0, hasHeader ? topRow - 1 : topRow + 1)
}

/** What the cells need to be drawn at the current zoom, in pixels. */
export type GridLayout = { rowHeight: number; scale: number; widths: number[]; numberWidth: number }

export const isDrawerLayout = () => document.documentElement.dataset.layout === 'drawer'

// `widths` are at 100%; one entry per column, unnamed extra columns included.
export function gridLayout(widths: number[], columns: number, zoom: number): GridLayout {
  const scale = zoom / 100
  const sized = Array.from({ length: columns }, (_, column) => Math.round(widthAt(widths, column) * scale))
  return { rowHeight: rowHeight(zoom, isDrawerLayout()), scale, widths: sized, numberWidth: Math.round(NUMBER_WIDTH * scale) }
}

export const totalWidth = ({ widths, numberWidth }: GridLayout) => widths.reduce((sum, width) => sum + width, numberWidth)

/** The smallest width a dragged column border can give a column. */
export const MIN_RESIZE = 32
