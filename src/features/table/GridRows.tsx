import { useMemo } from 'react'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { RowStore } from './RowStore'
import { GridRow } from './GridRow'
import type { GridLayout, Range } from './tableLayout'

type GridRowsProps = {
  store: RowStore
  layout: GridLayout
  /** Columns in the DOM; `last` is exclusive. */
  columns: Range
  /** Data rows in the DOM; `last` is exclusive. */
  range: { first: number; last: number }
  /** The proportional scroll: rows are placed from the row at the top. */
  scaled: boolean
  topRow: number
  width: number
  /** Rows above the first data row in the numbering: 1 for the header of a sheet. */
  numbering: number
  /** The styles of the sheet, which the cells point into. */
  styles?: CellStyle[]
  /** The rows of the sheet that are the header of an Excel table. */
  headerRows?: number[]
}

// The data rows near the screen. With the real scroll each sits at its own
// offset in the spacer. With the proportional one (a spacer too tall to be
// real) a layer stuck to the top of the stage holds them, placed from the
// row at the top, so they stay on screen however far the scrollbar is. The
// negative margin takes back the header's place, which comes first.
export function GridRows({ store, layout, columns, range, scaled, topRow, width, numbering, styles, headerRows }: GridRowsProps) {
  const marked = useMemo(() => new Set(headerRows), [headerRows])
  const origin = scaled ? topRow : 0
  const rows = Array.from({ length: Math.max(0, range.last - range.first) }, (_, offset) => range.first + offset)
  const items = rows.map((index) => <GridRow key={index} index={index} number={index + 1 + numbering} tableHeader={marked.has(index + 1 + numbering)} cells={store.row(index)} layout={layout} columns={columns} styles={styles} top={(index - origin + 1) * layout.rowHeight} />)
  if (!scaled) return items
  return (
    <div className="sticky top-0 h-0" style={{ width, marginTop: -layout.rowHeight }}>
      {items}
    </div>
  )
}
