import { useTranslation } from 'react-i18next'
import type { CellKind } from '@/lib/bindings/CellKind'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { ActiveLanguage } from '@/lib/i18n/language'
import { formatCell } from './cellFormat'

export const CELL = 'shrink-0 truncate border-b border-r border-line-3 px-[10px]'

// Where a typed cell sits (Design/specs/15-tabela.md, "Valores das células").
const LOOK: Record<CellKind, string> = {
  Text: 'text-left text-tx-2',
  Number: 'text-right text-tx-2',
  Date: 'text-right text-tx-2',
  Boolean: 'text-center text-tx-2',
  Error: 'text-center text-tx-8',
}

type GridCellProps = { cell: TableCell | undefined; width: number; rowHeight: number; scale: number }

// One field: a single line with an ellipsis, the whole text in the title. A
// field the core cut says so, in the text and in the title.
export function GridCell({ cell, width, rowHeight, scale }: GridCellProps) {
  const { t, i18n } = useTranslation()
  const style = { width, height: rowHeight, lineHeight: `${rowHeight}px`, fontSize: 12 * scale }
  if (!cell) return <div role="cell" style={style} className={`${CELL} font-mono ${LOOK.Text}`} />
  const language: ActiveLanguage = i18n.language === 'en' ? 'en' : 'pt-BR'
  const text = formatCell(cell, language, { true: t('table.true'), false: t('table.false') })
  return (
    <div role="cell" title={cell.truncated ? t('table.fieldCut') : text} style={style} className={`${CELL} font-mono ${LOOK[cell.kind]}`}>
      {cell.truncated ? `${text}…` : text}
    </div>
  )
}
