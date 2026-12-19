import { useTranslation } from 'react-i18next'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { HeaderCellMetadata } from '@/lib/bindings/HeaderCellMetadata'
import { CELL } from './GridCell'
import { ColumnSpacer } from './ColumnSpacer'
import { HeaderCell } from './HeaderCell'
import { type GridLayout, type Range, columnsWidth } from './tableLayout'

type GridHeaderProps = {
  names: string[]
  /** The names come from the file; otherwise they are A, B, C…. */
  named: boolean
  layout: GridLayout
  /** Columns in the DOM; `last` is exclusive. */
  columns: Range
  onResize: (column: number, width: number) => void
  /** What the styled cells of the header carry besides their text. */
  metadata?: (HeaderCellMetadata | null)[]
  /** The styles of the sheet, which `metadata[i].style` points into. */
  styles?: CellStyle[]
}

// The header row, fixed at the top while the grid scrolls. The corner above
// the row numbers is fixed on the left too.
export function GridHeader({ names, named, layout, columns, onResize, metadata, styles }: GridHeaderProps) {
  const { t } = useTranslation()
  const { rowHeight, numberWidth, scale } = layout
  const corner = { height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: 12 * scale, width: numberWidth }
  return (
    <div role="row" aria-rowindex={1} className="sticky top-0 z-[2] flex bg-surf-2" style={{ height: rowHeight }}>
      <div role="columnheader" aria-label={t('table.rowNumber')} className={`${CELL} sticky left-0 z-[1] bg-surf-2`} style={corner} />
      <ColumnSpacer width={layout.offsets[columns.first]} />
      {layout.widths.slice(columns.first, columns.last).map((width, offset) => {
        const column = columns.first + offset
        return (
          <HeaderCell
            key={column}
            name={names[column]}
            named={named}
            width={width}
            rowHeight={rowHeight}
            scale={scale}
            metadata={metadata?.[column]}
            styles={styles}
            onResize={(next) => onResize(column, next)}
          />
        )
      })}
      <ColumnSpacer width={columnsWidth(layout) - layout.offsets[columns.last]} />
    </div>
  )
}
