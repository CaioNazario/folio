import { type ReactNode, useEffect } from 'react'
import type { Reading } from '@/features/document/types'
import type { ReaderState } from '@/features/document/useReaderState'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { StageFailed } from '@/features/document/components/StageFailed'
import { closeTable } from './api'
import { SheetTabs } from './SheetTabs'
import { TableView } from './TableView'
import { useTableSession } from './useTableSession'

type TableDisplayProps = {
  id: string
  info: TableInfo
  reader: ReaderState
  reading: Reading
  onReload: () => void
  showInFolder: ReactNode
}

// Releases the core's count and index when the document leaves the stage.
function useCloseOnExit(id: string) {
  useEffect(() => () => void closeTable(id).catch(console.error), [id])
}

// A CSV, TSV or spreadsheet in the stage (Design/specs/15-tabela.md). Toggling the header
// or switching the sheet builds a new view.
export function TableDisplay({ id, info, reader, reading, onReload, showInFolder }: TableDisplayProps) {
  const session = useTableSession(id, info, reading, onReload)
  useCloseOnExit(id)
  const { info: shown } = session
  return (
    <>
      {session.failed === null ? (
        <TableView
          key={`${shown.sheet}-${shown.hasHeader}`}
          id={id}
          info={shown}
          startRow={session.startRow}
          reader={reader}
          scroller={reading.pageRef}
          onTop={session.reportTop}
          onToggleHeader={session.toggleHeader}
          onChanged={session.reload}
          showInFolder={showInFolder}
        />
      ) : (
        <StageFailed onRetry={() => session.selectSheet(session.failed ?? 0)} showInFolder={showInFolder} />
      )}
      {shown.sheets && shown.sheet !== null && <SheetTabs sheets={shown.sheets} current={session.failed ?? shown.sheet} onSelect={session.selectSheet} />}
    </>
  )
}
