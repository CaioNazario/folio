import { type RefObject, useRef, useState } from 'react'
import { savePosition } from '@/features/document/api'
import type { Reading } from '@/features/document/types'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { setTableHeader } from './api'
import { reportFailure } from './tableErrors'
import { rowAfterHeaderChange } from './tableLayout'

// The row at the top the first time: where the reader stopped, as a 0-based index.
export const startRowOf = ({ position }: TableInfo) => (position?.kind === 'Row' ? Math.max(0, position.row - 1) : 0)

type View = { info: TableInfo; startRow: number }

// A file that changed on disk: the position is saved and the document reopens.
function reloadAt(id: string, top: RefObject<number>, onReload: () => void) {
  savePosition(id, { kind: 'Row', row: top.current + 1 }).catch(console.error).finally(onReload)
}

// The header choice rebuilds the view keeping the same line on top.
function toggleHeader(id: string, hasHeader: boolean, top: RefObject<number>, set: (view: View) => void, reload: () => void) {
  setTableHeader(id, !hasHeader).then((info) => {
    top.current = rowAfterHeaderChange(top.current, info.hasHeader)
    set({ info, startRow: top.current })
  }, (error: unknown) => reportFailure(error, reload))
}

// What survives the grid being rebuilt: the header choice and the row at the top.
export function useTableSession(id: string, initial: TableInfo, reading: Reading, onReload: () => void) {
  const [view, setView] = useState<View>({ info: initial, startRow: startRowOf(initial) })
  const top = useRef(view.startRow)
  const reload = () => reloadAt(id, top, onReload)
  const reportTop = (row: number) => {
    top.current = row
    reading.onPosition({ kind: 'Row', row: row + 1 })
  }
  return { ...view, reportTop, reload, toggleHeader: () => toggleHeader(id, view.info.hasHeader, top, setView, reload) }
}
