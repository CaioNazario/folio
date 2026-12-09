import { useCallback, useState } from 'react'
import type { TableCell } from '@/lib/bindings/TableCell'
import { columnWidths } from './tableLayout'

// The width of each column at 100%: from the first rows, then whatever the
// reader drags. Not saved (Design/specs/15-tabela.md, "Largura das colunas").
export function useColumnWidths(names: string[], rows: TableCell[][]) {
  const [widths, setWidths] = useState(() => columnWidths(names, rows))
  const setWidth = useCallback((column: number, width: number) => {
    setWidths((previous) => Object.assign([...previous], { [column]: width }))
  }, [])
  return { widths, setWidth }
}
