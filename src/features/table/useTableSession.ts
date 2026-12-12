import { type RefObject, useRef, useState } from 'react'
import { savePosition } from '@/features/document/api'
import type { Reading } from '@/features/document/types'
import type { ReadingPosition } from '@/lib/bindings/ReadingPosition'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { openTable, setTableHeader } from './api'
import { isBridgeError } from '@/lib/i18n/errors'
import { reportFailure } from './tableErrors'
import { rowAfterHeaderChange } from './tableLayout'

// The row at the top the first time: where the reader stopped, as a 0-based index.
export const startRowOf = ({ position }: TableInfo) =>
  position?.kind === 'Row' || position?.kind === 'Sheet' ? Math.max(0, position.row - 1) : 0

// The position to save for the 0-based `row` at the top: of a sheet, when it is one.
export const positionOf = ({ sheet }: TableInfo, row: number): ReadingPosition =>
  sheet === null ? { kind: 'Row', row: row + 1 } : { kind: 'Sheet', sheet, row: row + 1 }

/** `failed` is the sheet that could not be opened: the stage says so and the tabs stay. */
type View = { info: TableInfo; startRow: number; failed: number | null }

type Session = {
  id: string
  view: View
  top: RefObject<number>
  /** The top row each sheet had when the reader left it, in this session. */
  tops: RefObject<Map<number, number>>
  set: (view: View) => void
  reading: Reading
  reload: () => void
}

// A file that changed on disk: the position is saved and the document reopens.
function reloadAt(id: string, info: TableInfo, top: RefObject<number>, onReload: () => void) {
  savePosition(id, positionOf(info, top.current)).catch(console.error).finally(onReload)
}

// The header choice rebuilds the view keeping the same line on top.
function toggleHeader({ id, view, top, set, reload }: Session) {
  const { info } = view
  setTableHeader(id, !info.hasHeader, info.sheet ?? undefined).then((next) => {
    top.current = rowAfterHeaderChange(top.current, next.hasHeader)
    set({ info: next, startRow: top.current, failed: null })
  }, (error: unknown) => reportFailure(error, reload))
}

// A sheet that does not open leaves the open one as it was and says so.
function failSheet(error: unknown, view: View, set: (view: View) => void, sheet: number, reload: () => void) {
  if (isBridgeError(error) && error.kind === 'DocumentChanged') return reportFailure(error, reload)
  console.error(error)
  set({ ...view, failed: sheet })
}

// Another sheet opens on the row it had when the reader left it, or on the
// saved position, and becomes the one the position is saved for.
function selectSheet({ id, view, top, tops, set, reading, reload }: Session, sheet: number) {
  if (sheet === view.info.sheet && view.failed === null) return
  if (view.failed === null) tops.current.set(view.info.sheet ?? 0, top.current)
  openTable(id, { sheet }).then((info) => {
    top.current = tops.current.get(sheet) ?? startRowOf(info)
    set({ info, startRow: top.current, failed: null })
    reading.onPosition(positionOf(info, top.current))
  }, (error: unknown) => failSheet(error, view, set, sheet, reload))
}

// What survives the grid being rebuilt: the header choice, the open sheet and
// the row at the top of each sheet.
export function useTableSession(id: string, initial: TableInfo, reading: Reading, onReload: () => void) {
  const [view, set] = useState<View>({ info: initial, startRow: startRowOf(initial), failed: null })
  const top = useRef(view.startRow)
  const tops = useRef(new Map<number, number>())
  const reload = () => reloadAt(id, view.info, top, onReload)
  const session: Session = { id, view, top, tops, set, reading, reload }
  const reportTop = (row: number) => {
    top.current = row
    reading.onPosition(positionOf(view.info, row))
  }
  return { ...view, reportTop, reload, toggleHeader: () => toggleHeader(session), selectSheet: (sheet: number) => selectSheet(session, sheet) }
}
