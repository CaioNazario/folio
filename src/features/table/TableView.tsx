import type { ReactNode } from 'react'
import type { Reading } from '@/features/document/types'
import type { ReaderState } from '@/features/document/useReaderState'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { TableBody } from './TableBody'
import { TableToolbar } from './TableToolbar'
import { useTableRows } from './useTableRows'

type TableViewProps = {
  info: TableInfo
  startRow: number
  reader: ReaderState
  scroller: Reading['pageRef']
  onTop: (row: number) => void
  onToggleHeader: () => void
  onChanged: () => void
  showInFolder: ReactNode
  id: string
}

// Toolbar and grid for one sheet and header choice: the rows store lives as
// long as they do.
export function TableView({ id, info, startRow, reader, scroller, onTop, onToggleHeader, onChanged, showInFolder }: TableViewProps) {
  const store = useTableRows(id, info.rows, onChanged, info.sheet ?? undefined)
  const { counted, complete } = store.progress
  return (
    <>
      {!reader.fullscreen && (
        <TableToolbar reader={reader} rows={counted} complete={complete} hasHeader={info.hasHeader} onToggleHeader={onToggleHeader} />
      )}
      <TableBody store={store} info={info} startRow={startRow} zoom={reader.zoom} onZoom={reader.setZoom} onTop={onTop} scroller={scroller} showInFolder={showInFolder} />
    </>
  )
}
