import type { ComponentProps } from 'react'
import { useTranslation } from 'react-i18next'
import { StageMessage } from '@/features/document/components/StageMessage'
import { ReadFailedBand } from './ReadFailedBand'
import type { RowStore } from './RowStore'
import { TableGrid } from './TableGrid'

type TableBodyProps = { store: RowStore } & Omit<ComponentProps<typeof TableGrid>, 'store'>

// The grid with its failure band, or the empty state when the file has no rows.
export function TableBody({ store, ...grid }: TableBodyProps) {
  const { t } = useTranslation()
  const { counted, complete, failedAfterRow } = store.progress
  if (complete && counted === 0 && failedAfterRow === null) return <StageMessage>{t('table.empty')}</StageMessage>
  return (
    <>
      <TableGrid store={store} {...grid} />
      {failedAfterRow !== null && <ReadFailedBand row={failedAfterRow} />}
    </>
  )
}
