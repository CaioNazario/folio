import { useCallback, useMemo, useState, useSyncExternalStore } from 'react'
import type { HeaderCellMetadata } from '@/lib/bindings/HeaderCellMetadata'
import type { SheetLook } from '@/lib/bindings/SheetLook'
import type { TableCell } from '@/lib/bindings/TableCell'
import { columnGeometry, columnWidths, gridLayout } from './tableLayout'
import { gridMeasure, subscribeFontLoads } from './textMeasure'
import { useCellTexts } from './useCellDisplay'

// The width of each column at 100%: from the file, else from the first rows,
// and over that whatever the reader dragged. Only the dragged widths are kept:
// the others follow the language and the fonts. Not saved
// (Design/specs/15-tabela.md, "Largura das colunas").
export function useColumnWidths(names: string[], rows: TableCell[][], look?: SheetLook | null, header?: (HeaderCellMetadata | null)[] | null) {
  const measured = useMeasuredWidths(names, rows, look, header)
  const [dragged, setDragged] = useState<Record<number, number>>({})
  const widths = useMemo(() => Object.assign([...measured], dragged), [measured, dragged])
  const setWidth = useCallback((column: number, width: number) => {
    setDragged((previous) => ({ ...previous, [column]: width }))
  }, [])
  return { widths, setWidth }
}

// Measuring reads every sampled cell: not done again on scroll.
function useMeasuredWidths(names: string[], rows: TableCell[][], look?: SheetLook | null, header?: (HeaderCellMetadata | null)[] | null) {
  const { language, booleans } = useCellTexts()
  const { true: yes, false: no } = booleans
  const measure = useSyncExternalStore(subscribeFontLoads, gridMeasure)
  return useMemo(() => {
    const shown = { language, booleans: { true: yes, false: no }, styles: look?.styles, header }
    return columnWidths(names, rows, measure, shown, look)
  }, [names, rows, look, header, language, yes, no, measure])
}

// The grid geometry. What grows with the columns (sizes, offsets) is rebuilt
// only when the widths, the column count or the zoom change, not on every
// render: a sheet can have thousands of columns.
export function useGridLayout(widths: number[], columns: number, zoom: number) {
  const geometry = useMemo(() => columnGeometry(widths, columns, zoom), [widths, columns, zoom])
  return gridLayout(geometry, zoom)
}
