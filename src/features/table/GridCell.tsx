import { useTranslation } from 'react-i18next'
import type { TableCell } from '@/lib/bindings/TableCell'

export const CELL = 'shrink-0 truncate border-b border-r border-line-3 px-[10px]'

type GridCellProps = { cell: TableCell | undefined; width: number; rowHeight: number; scale: number }

// One field: a single line with an ellipsis, the whole text in the title. A
// field the core cut says so, in the text and in the title.
export function GridCell({ cell, width, rowHeight, scale }: GridCellProps) {
  const { t } = useTranslation()
  const style = { width, height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: 12 * scale }
  const look = `${CELL} font-mono text-tx-2`
  if (!cell) return <div role="cell" style={style} className={look} />
  return (
    <div role="cell" title={cell.truncated ? t('table.fieldCut') : cell.text} style={style} className={look}>
      {cell.truncated ? `${cell.text}…` : cell.text}
    </div>
  )
}
