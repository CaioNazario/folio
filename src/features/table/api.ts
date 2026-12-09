import { invoke } from '@tauri-apps/api/core'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import type { TableRows } from '@/lib/bindings/TableRows'

// Opens the table: columns, header, the first rows and the saved position;
// the core starts counting the rows in the background.
export function openTable(id: string): Promise<TableInfo> {
  return invoke<TableInfo>('open_table', { id })
}

// `count` data rows (at most 500) from data row `start`, counted from 0.
export function tableRows(id: string, start: number, count: number): Promise<TableRows> {
  return invoke<TableRows>('table_rows', { id, start, count })
}

export function setTableHeader(id: string, hasHeader: boolean): Promise<TableInfo> {
  return invoke<TableInfo>('set_table_header', { id, hasHeader })
}

// Stops the counting and drops the index; called when the document closes.
export function closeTable(id: string): Promise<void> {
  return invoke('close_table', { id })
}
