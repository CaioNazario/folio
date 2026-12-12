import type { ComponentProps, ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { StageMessage } from '@/features/document/components/StageMessage'
import { ReadFailedBand } from './ReadFailedBand'
import type { RowStore } from './RowStore'
import { TableGrid } from './TableGrid'

type TableBodyProps = { store: RowStore; showInFolder: ReactNode } & Omit<ComponentProps<typeof TableGrid>, 'store'>

// The grid with its failure band, or the state that replaces it: a sheet
// above the cell limit, or a file (a sheet) with no rows.
export function TableBody({ store, showInFolder, ...grid }: TableBodyProps) {
  const { t } = useTranslation()
  const { counted, complete, failedAfterRow } = store.progress
  if (grid.info.sheetTooLarge !== null) return <StageMessage actions={showInFolder}>{t('table.sheetTooLarge', { maxCells: grid.info.sheetTooLarge })}</StageMessage>
  if (complete && counted === 0 && failedAfterRow === null) return <StageMessage>{t(grid.info.sheet === null ? 'table.empty' : 'table.sheetEmpty')}</StageMessage>
  return (
    <>
      <TableGrid store={store} {...grid} />
      {failedAfterRow !== null && <ReadFailedBand row={failedAfterRow} />}
    </>
  )
}
