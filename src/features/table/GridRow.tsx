import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { TableCell } from '@/lib/bindings/TableCell'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import { CELL, GridCell } from './GridCell'
import { ColumnSpacer } from './ColumnSpacer'
import { type GridLayout, type Range, columnsWidth } from './tableLayout'

type GridRowProps = {
  /** 0-based data row. */
  index: number
  /** What the row number column shows: the row of the sheet in a spreadsheet. */
  number: number
  /** The row is the header of an Excel table: its number is marked. */
  tableHeader: boolean
  /** Undefined while the chunk with this row has not arrived. */
  cells: TableCell[] | undefined
  layout: GridLayout
  /** Columns in the DOM; `last` is exclusive. */
  columns: Range
  /** Distance from the top of the grid, header included. */
  top: number
  /** The styles of the sheet, which the cells point into. */
  styles?: CellStyle[]
}

// A data row: its number, fixed on the left, and its cells. A row not loaded
// yet is an empty band, without a spinner.
export function GridRow({ index, number, tableHeader, cells, layout, columns, top, styles }: GridRowProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const { rowHeight, numberWidth, scale } = layout
  const numberStyle = { width: numberWidth, height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: 11 * scale }
  return (
    <div role="row" aria-rowindex={index + 2} className="absolute left-0 flex" style={{ top, height: rowHeight }}>
      <div role="rowheader" aria-label={tableHeader ? t('table.tableHeaderRow', { row: format.number(number) }) : undefined} style={numberStyle} className={`${CELL} sticky left-0 z-[1] bg-surf-2 px-[10px] text-right tabular-nums ${tableHeader ? 'font-semibold text-tx-1' : 'text-tx-8'}`}>
        {tableHeader && <span aria-hidden className="absolute inset-y-0 left-0 w-0.5 bg-nav-accent" />}
        {format.number(number)}
      </div>
      {cells ? (
        <RowCells cells={cells} layout={layout} columns={columns} styles={styles} />
      ) : (
        <div role="cell" className="border-b border-line-3 bg-surf-2" style={{ width: columnsWidth(layout), height: rowHeight }} />
      )}
    </div>
  )
}

type RowCellsProps = { cells: TableCell[]; layout: GridLayout; columns: Range; styles?: CellStyle[] }

// The cells of the columns in the DOM, between the spacers of the others.
function RowCells({ cells, layout, columns, styles }: RowCellsProps) {
  const { offsets, widths, rowHeight, scale } = layout
  const shown = widths.slice(columns.first, columns.last)
  return (
    <>
      <ColumnSpacer width={offsets[columns.first]} />
      {shown.map((width, offset) => (
        <GridCell key={columns.first + offset} cell={cells[columns.first + offset]} width={width} rowHeight={rowHeight} scale={scale} styles={styles} />
      ))}
      <ColumnSpacer width={columnsWidth(layout) - offsets[columns.last]} />
    </>
  )
}
