import { useEffect } from 'react'
import type { Reading } from '@/features/document/types'
import type { ReaderState } from '@/features/document/useReaderState'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { closeTable } from './api'
import { TableView } from './TableView'
import { useTableSession } from './useTableSession'

type TableDisplayProps = { id: string; info: TableInfo; reader: ReaderState; reading: Reading; onReload: () => void }

// Releases the core's count and index when the document leaves the stage.
function useCloseOnExit(id: string) {
  useEffect(() => () => void closeTable(id).catch(console.error), [id])
}

// A CSV or TSV in the stage (Design/specs/15-tabela.md). Toggling the header
// builds a new view, keeping the line at the top.
export function TableDisplay({ id, info, reader, reading, onReload }: TableDisplayProps) {
  const session = useTableSession(id, info, reading, onReload)
  useCloseOnExit(id)
  return (
    <TableView
      key={String(session.info.hasHeader)}
      id={id}
      info={session.info}
      startRow={session.startRow}
      reader={reader}
      scroller={reading.pageRef}
      onTop={session.reportTop}
      onToggleHeader={session.toggleHeader}
      onChanged={session.reload}
    />
  )
}
