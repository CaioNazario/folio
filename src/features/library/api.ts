import { invoke } from '@tauri-apps/api/core'

/** The JPEG of the cover of a document (command `document_cover`); no bytes means no cover. */
export function documentCover(id: string): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>('document_cover', { id })
}
