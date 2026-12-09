import { type RefObject, useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { usePinchZoom } from '@/features/document/usePinchZoom'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { GridHeader } from './GridHeader'
import { GridRow } from './GridRow'
import type { RowStore } from './RowStore'
import { gridLayout, renderRange, totalWidth } from './tableLayout'
import { useColumnWidths } from './useColumnWidths'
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
// the scroll range, and only the rows near the screen exist in the DOM, each
// at its own offset. The header and the row numbers stay fixed.
export function TableGrid({ store, info, startRow, zoom, onZoom, onTop, scroller }: TableGridProps) {
  const { t } = useTranslation()
  const { counted, complete } = store.progress
  const { widths, setWidth } = useColumnWidths(info.columns, info.rows.rows)
  const layout = gridLayout(widths, Math.max(info.columns.length, store.columnsSeen), zoom)
  const scroll = useGridScroll(scroller, { rowHeight: layout.rowHeight, startRow, total: counted, complete, onTop })
  const range = renderRange(scroll.topRow, scroll.viewportRows, counted)
  usePinchZoom(scroller, zoom, onZoom)
  const { first, last } = range
  useEffect(() => store.ensure({ first, last }), [store, first, last, counted])
  const rows = Array.from({ length: Math.max(0, last - first) }, (_, offset) => first + offset)
  return (
    <div
      ref={scroller as RefObject<HTMLDivElement | null>} // the page ref is typed for any element
      role="table"
      aria-label={t('table.label')}
      aria-rowcount={counted + 1}
      onScroll={scroll.onScroll}
      onWheel={scroll.cancelPending}
      onTouchStart={scroll.cancelPending}
      className="min-h-0 flex-1 touch-pan-x touch-pan-y overflow-auto bg-surf-1 select-text"
    >
      <div className="relative" style={{ width: totalWidth(layout), height: (counted + 1) * layout.rowHeight }}>
        <GridHeader names={info.columns} named={info.hasHeader} layout={layout} onResize={setWidth} />
        {rows.map((index) => (
          <GridRow key={index} index={index} cells={store.row(index)} layout={layout} top={(index + 1) * layout.rowHeight} />
        ))}
      </div>
    </div>
  )
}
