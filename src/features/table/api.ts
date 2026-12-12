import { invoke } from '@tauri-apps/api/core'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import type { TableRows } from '@/lib/bindings/TableRows'

// Opens the table: columns, header, the first rows and the saved position;
// the core starts counting the rows in the background. A spreadsheet opens on
// `sheet` (its number in the workbook, from 1) and a protected XLSX with `password`.
export function openTable(id: string, { sheet, password }: { sheet?: number; password?: string | null } = {}): Promise<TableInfo> {
  return invoke<TableInfo>('open_table', { id, sheet, password: password ?? undefined })
}

// `count` data rows (at most 500) from data row `start`, counted from 0; of
// `sheet` when it is a spreadsheet.
export function tableRows(id: string, start: number, count: number, sheet?: number): Promise<TableRows> {
  return invoke<TableRows>('table_rows', { id, sheet, start, count })
}

// The header choice of the table, or of `sheet` of a spreadsheet.
export function setTableHeader(id: string, hasHeader: boolean, sheet?: number): Promise<TableInfo> {
  return invoke<TableInfo>('set_table_header', { id, sheet, hasHeader })
}

// Stops the counting and drops the index; called when the document closes.
export function closeTable(id: string): Promise<void> {
  return invoke('close_table', { id })
}
