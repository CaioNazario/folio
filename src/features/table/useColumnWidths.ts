import { useCallback, useMemo, useState } from 'react'
import type { SheetLook } from '@/lib/bindings/SheetLook'
import type { TableCell } from '@/lib/bindings/TableCell'
import { columnGeometry, columnWidths, fileColumnWidths, gridLayout } from './tableLayout'

// The width of each column at 100%: from the file, else from the first rows,
// then whatever the reader drags. Not saved (Design/specs/15-tabela.md, "Largura das colunas").
export function useColumnWidths(names: string[], rows: TableCell[][], look?: SheetLook | null) {
  const [widths, setWidths] = useState(() => fileColumnWidths(look, columnWidths(names, rows)))
  const setWidth = useCallback((column: number, width: number) => {
    setWidths((previous) => Object.assign([...previous], { [column]: width }))
  }, [])
  return { widths, setWidth }
}

// The grid geometry. What grows with the columns (sizes, offsets) is rebuilt
// only when the widths, the column count or the zoom change, not on every
// render: a sheet can have thousands of columns.
export function useGridLayout(widths: number[], columns: number, zoom: number) {
  const geometry = useMemo(() => columnGeometry(widths, columns, zoom), [widths, columns, zoom])
  return gridLayout(geometry, zoom)
}
