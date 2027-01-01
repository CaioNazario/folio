import { type RefObject, type UIEvent, useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { usePinchZoom } from '@/features/document/usePinchZoom'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { GridHeader } from './GridHeader'
import { GridRows } from './GridRows'
import type { RowStore } from './RowStore'
import { StageEnd } from '@/features/document/components/StageEnd'
import { renderRange, totalWidth } from './tableLayout'
import { useColumnWidths, useGridLayout } from './useColumnWidths'
import { useColumnWindow } from './useColumnWindow'
import { useGridScroll } from './useGridScroll'

type TableGridProps = {
  store: RowStore
  info: TableInfo
  startRow: number
  zoom: number
  onZoom: (zoom: number) => void
  onTop: (row: number) => void
  /** The scrolling element, also moved by the page keys. */
  scroller: RefObject<HTMLElement | null>
}

// The virtual grid (Design/specs/15-tabela.md, "Palco"): a tall spacer sets
// the scroll range (capped, then proportional), and only the rows near the
// screen exist in the DOM. The header and the row numbers stay fixed.
export function TableGrid({ store, info, startRow, zoom, onZoom, onTop, scroller }: TableGridProps) {
  const { t } = useTranslation()
  const { counted, complete } = store.progress
  const { widths, setWidth } = useColumnWidths(info.columns, info.rows.rows, info.sheetLook, info.headerCellMetadata)
  const layout = useGridLayout(widths, Math.max(info.columns.length, store.columnsSeen), zoom)
  const scroll = useGridScroll(scroller, { rowHeight: layout.rowHeight, startRow, total: counted, complete, onTop })
  const columns = useColumnWindow(scroller, layout.offsets, layout.numberWidth)
  const range = renderRange(scroll.topRow, scroll.viewportRows, counted)
  const onScroll = (event: UIEvent<HTMLElement>) => {
    scroll.onScroll(event)
    columns.onScroll(event)
  }
  usePinchZoom(scroller, zoom, onZoom)
  const { first, last } = range
  useEffect(() => store.ensure({ first, last }), [store, first, last, counted])
  return (
    <div
      ref={scroller as RefObject<HTMLDivElement | null>} // the page ref is typed for any element
      role="table"
      aria-label={t('table.label')}
      aria-rowcount={counted + 1}
      onScroll={onScroll}
      onWheel={scroll.cancelPending}
      onTouchStart={scroll.cancelPending}
      className="min-h-0 flex-1 touch-pan-x touch-pan-y overflow-auto bg-surf-1 select-text"
    >
      <div className="relative" style={{ width: totalWidth(layout), height: scroll.spacer }}>
        <GridHeader names={info.columns} named={info.hasHeader} layout={layout} columns={columns.range} onResize={setWidth} metadata={info.headerCellMetadata} styles={info.sheetLook?.styles} />
        <GridRows store={store} layout={layout} columns={columns.range} range={range} scaled={scroll.scaled} topRow={scroll.topRow} width={totalWidth(layout)} styles={info.sheetLook?.styles} headerRows={info.sheetLook?.headerRows} numbering={info.sheet !== null && info.hasHeader ? 1 : 0} />
      </div>
      <StageEnd />
    </div>
  )
}
