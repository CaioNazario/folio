import { invoke } from '@tauri-apps/api/core'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'

export function listLibrary(): Promise<LibraryDocument[]> {
  return invoke('list_library')
}

/** JPEG bytes of the cover; empty when the document has none. */
export function getDocumentCover(id: string): Promise<ArrayBuffer> {
  return invoke('document_cover', { id })
}
