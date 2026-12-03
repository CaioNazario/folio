import { invoke } from '@tauri-apps/api/core'
import type { TrashItem } from '@/lib/bindings/TrashItem'

// Wrappers of the Folio trash commands (specs/11-lixeira.md).

export function listTrash(): Promise<TrashItem[]> {
  return invoke<TrashItem[]>('list_trash')
}

export function restoreFromTrash(id: string): Promise<void> {
  return invoke('restore_from_trash', { id })
}

// Deletes everything for good; the dialog has asked first.
export function emptyTrash(): Promise<number> {
  return invoke<number>('empty_trash')
}
