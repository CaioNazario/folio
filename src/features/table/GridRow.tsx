import type { TableCell } from '@/lib/bindings/TableCell'
import { useFormat } from '@/lib/i18n/useFormat'
import { CELL, GridCell } from './GridCell'
import type { GridLayout } from './tableLayout'

type GridRowProps = {
  /** 0-based data row. */
  index: number
  /** What the row number column shows: the row of the sheet in a spreadsheet. */
  number: number
  /** Undefined while the chunk with this row has not arrived. */
  cells: TableCell[] | undefined
  layout: GridLayout
  /** Distance from the top of the grid, header included. */
  top: number
}

// A data row: its number, fixed on the left, and its cells. A row not loaded
// yet is an empty band, without a spinner.
export function GridRow({ index, number, cells, layout, top }: GridRowProps) {
  const format = useFormat()
  const { rowHeight, numberWidth, scale } = layout
  const numberStyle = { width: numberWidth, height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: 11 * scale }
  return (
    <div role="row" aria-rowindex={index + 2} className="absolute left-0 flex" style={{ top, height: rowHeight }}>
      <div role="rowheader" style={numberStyle} className={`${CELL} sticky left-0 z-[1] bg-surf-2 px-[10px] text-right font-mono text-tx-8`}>
        {format.number(number)}
      </div>
      {cells ? (
        layout.widths.map((width, column) => <GridCell key={column} cell={cells[column]} width={width} rowHeight={rowHeight} scale={scale} />)
      ) : (
        <div role="cell" className="border-b border-line-3 bg-surf-2" style={{ width: layout.widths.reduce((sum, width) => sum + width, 0), height: rowHeight }} />
      )}
    </div>
  )
}
