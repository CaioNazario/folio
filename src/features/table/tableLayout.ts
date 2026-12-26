import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { HeaderCellMetadata } from '@/lib/bindings/HeaderCellMetadata'
import type { SheetLook } from '@/lib/bindings/SheetLook'
import type { TableCell } from '@/lib/bindings/TableCell'
import { resolveStyle } from './cellLook'
import { MEASURED_CHARS, type ShownCells, shownCellWidth } from './shownCellWidth'
import { BASE_SIZE, gridMeasure, type Measure } from './textMeasure'
import { columnOffsets } from './visibleColumns'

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
/** Cells read to size the columns: a wide sheet samples fewer rows. */
const SAMPLE_CELLS = 100_000
/** The 10px on each side of a cell. */
const CELL_PADDING = 20
/** Bounds of a width that comes from the file, at 100%. */
const MIN_FILE_COLUMN = 32
const MAX_FILE_COLUMN = 640
/** The least a character of a file width takes: a wider digit of the grid's font
 *  widens it, a narrower one does not, as the cell padding does not shrink. */
const FILE_CHAR_WIDTH = 7.6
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

// The width of each column at 100%: the one the file gives it, else the widest
// text of the first rows, or of the header, as each cell shows it.
export function columnWidths(names: string[], rows: TableCell[][], measure: Measure = gridMeasure(), shown: ShownCells = {}, look?: SheetLook | null): number[] {
  const sampled = Math.floor(SAMPLE_CELLS / Math.max(1, names.length))
  const sample = rows.slice(0, Math.max(1, Math.min(SAMPLE_ROWS, sampled)))
  const cellWidth = shownCellWidth(measure, shown, rowHeight(100, isDrawerLayout()))
  const estimate = (name: string, column: number) => {
    const widest = sample.reduce((max, row) => Math.max(max, row[column] ? cellWidth(row[column]) : 0), headerWidth(name, shown.header?.[column], shown.styles, measure, cellWidth))
    return clamp(widest + CELL_PADDING, MIN_COLUMN, MAX_COLUMN)
  }
  // A column the file sizes is not measured: the file width replaces the 0.
  const estimates = names.map((name, column) => (fileColumnWidth(look, column, measure.digit) === undefined ? estimate(name, column) : 0))
  return fileColumnWidths(look, estimates, measure.digit)
}

// A header cell is drawn like a body cell when its style resolves (HeaderCell);
// the others are bold.
function headerWidth(name: string, metadata: HeaderCellMetadata | null | undefined, styles: CellStyle[] | undefined, measure: Measure, cellWidth: (cell: TableCell) => number) {
  if (!metadata || !resolveStyle(styles, metadata.style)) return measure(name.slice(0, MEASURED_CHARS), true, BASE_SIZE)
  return cellWidth({ ...metadata, text: name })
}

const isUsable = (chars: number | null | undefined): chars is number => typeof chars === 'number' && Number.isFinite(chars) && chars > 0

// The width the file gives a column at 100%: its own, then the default of the
// sheet. Undefined when the file has neither.
function fileColumnWidth(look: SheetLook | null | undefined, column: number, digit = FILE_CHAR_WIDTH): number | undefined {
  const chars = [look?.widths[column], look?.defaultWidth].find(isUsable)
  return chars === undefined ? undefined : clamp(chars * Math.max(digit, FILE_CHAR_WIDTH), MIN_FILE_COLUMN, MAX_FILE_COLUMN)
}

// The initial width of each column at 100%: the one the file gives the column,
// then the default of the sheet, then the estimate by content.
export function fileColumnWidths(look: SheetLook | null | undefined, estimated: number[], digit?: number): number[] {
  return estimated.map((guess, column) => fileColumnWidth(look, column, digit) ?? guess)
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
export type GridLayout = {
  rowHeight: number
  scale: number
  widths: number[]
  /** Where each column starts, after the row numbers: one more entry than columns, the last is the total. */
  offsets: number[]
  numberWidth: number
}

/** The part of the layout that grows with the columns, so it can be memoized. */
export type ColumnGeometry = Pick<GridLayout, 'widths' | 'offsets'>

// `widths` are at 100%; one entry per column, unnamed extra columns included.
export function columnGeometry(widths: number[], columns: number, zoom: number): ColumnGeometry {
  const sized = Array.from({ length: columns }, (_, column) => Math.round(widthAt(widths, column) * (zoom / 100)))
  return { widths: sized, offsets: columnOffsets(sized) }
}

export const isDrawerLayout = () => document.documentElement.dataset.layout === 'drawer'

export function gridLayout(geometry: ColumnGeometry, zoom: number): GridLayout {
  const scale = zoom / 100
  return { ...geometry, rowHeight: rowHeight(zoom, isDrawerLayout()), scale, numberWidth: Math.round(NUMBER_WIDTH * scale) }
}

/** Width of all the columns, row numbers not included. */
export const columnsWidth = ({ offsets }: ColumnGeometry) => offsets[offsets.length - 1]

export const totalWidth = (layout: GridLayout) => layout.numberWidth + columnsWidth(layout)

/** The smallest width a dragged column border can give a column. */
export const MIN_RESIZE = 32
