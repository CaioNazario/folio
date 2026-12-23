import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { TableCell } from '@/lib/bindings/TableCell'
import { CellContent } from './CellContent'
import { cellLook, resolveStyle } from './cellLook'
import { useCellDisplay } from './useCellDisplay'

export const CELL = 'shrink-0 truncate border-b border-r border-line-3 px-[10px]'

type GridCellProps = {
  cell: TableCell | undefined
  width: number
  rowHeight: number
  scale: number
  /** The styles of the sheet, which `cell.style` points into. */
  styles?: CellStyle[]
}

// One field: a single line with an ellipsis, the whole text in the title. A
// field the core cut says so, in the text and in the title.
export function GridCell({ cell, width, rowHeight, scale, styles }: GridCellProps) {
  if (!cell) return <div role="cell" style={{ width, height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: 12 * scale }} className={`${CELL} tabular-nums text-left text-tx-2`} />
  return <FilledCell cell={cell} width={width} rowHeight={rowHeight} scale={scale} styles={styles} />
}

function FilledCell({ cell, width, rowHeight, scale, styles }: GridCellProps & { cell: TableCell }) {
  const style = resolveStyle(styles, cell.style)
  const display = useCellDisplay(cell, style)
  const look = cellLook(style, cell.kind, rowHeight, scale)
  const box = { width, height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: look.fontSize }
  return (
    <div role="cell" title={display.title} style={box} className={`${CELL} tabular-nums ${look.className}`}>
      <CellContent display={display} truncated={cell.truncated} />
    </div>
  )
}
