import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import { ColumnResizer } from './ColumnResizer'
import { CELL } from './GridCell'
import type { GridLayout } from './tableLayout'

type GridHeaderProps = {
  names: string[]
  /** The names come from the file; otherwise they are A, B, C…. */
  named: boolean
  layout: GridLayout
  onResize: (column: number, width: number) => void
}

// The header row, fixed at the top while the grid scrolls. The corner above
// the row numbers is fixed on the left too.
export function GridHeader({ names, named, layout, onResize }: GridHeaderProps) {
  const { t } = useTranslation()
  const { rowHeight, numberWidth, scale } = layout
  const cell = { height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: 12 * scale }
  return (
    <div role="row" aria-rowindex={1} className="sticky top-0 z-[2] flex bg-surf-2" style={{ height: rowHeight }}>
      <div role="columnheader" aria-label={t('table.rowNumber')} className={`${CELL} sticky left-0 z-[1] bg-surf-2`} style={{ ...cell, width: numberWidth }} />
      {layout.widths.map((width, column) => (
        <div
          key={column}
          role="columnheader"
          title={names[column]}
          style={{ ...cell, width }}
          className={cn(CELL, 'relative bg-surf-2 font-sans', named ? 'font-semibold text-tx-1' : 'text-tx-8')}
        >
          {names[column] ?? ''}
          <ColumnResizer width={width} scale={scale} onResize={(next) => onResize(column, next)} />
        </div>
      ))}
    </div>
  )
}
