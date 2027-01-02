import type { ReactNode } from 'react'
import { FormatControls } from '@/features/document/components/FormatControls'
import type { Reading } from '@/features/document/types'
import type { ReaderState } from '@/features/document/useReaderState'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { TableBody } from './TableBody'
import { TableControls } from './TableControls'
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

// Controls and grid of a sheet and header choice. The controls stay through a
// change of either, and keep the focus; the grid and its rows start over.
export function TableView({ id, info, startRow, reader, scroller, onTop, onToggleHeader, onChanged, showInFolder }: TableViewProps) {
  const choice = `${info.sheet}-${info.hasHeader}`
  const store = useTableRows(choice, id, info.rows, onChanged, info.sheet ?? undefined)
  const { counted, complete } = store.progress
  return (
    <>
      <FormatControls>
        <TableControls rows={counted} complete={complete} hasHeader={info.hasHeader} onToggleHeader={onToggleHeader} />
      </FormatControls>
      <TableBody key={choice} store={store} info={info} startRow={startRow} zoom={reader.zoom} onZoom={reader.setZoom} onTop={onTop} scroller={scroller} showInFolder={showInFolder} />
    </>
  )
}
