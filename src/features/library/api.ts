import { invoke } from '@tauri-apps/api/core'
import { type UnlistenFn, listen } from '@tauri-apps/api/event'
import type { LibraryResult } from '@/lib/bindings/LibraryResult'

/** The JPEG of the cover of a document (command `document_cover`); no bytes means no cover. */
export function documentCover(id: string): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>('document_cover', { id })
}

/** Every document of the workspace, from the newest change (command `query_library`). */
export function queryLibrary(): Promise<LibraryResult> {
  return invoke<LibraryResult>('query_library', { query: {} })
}

/** Metadata the listing lacked has been read (event `library-changed`). */
export function onLibraryChanged(handler: () => void): Promise<UnlistenFn> {
  return listen('library-changed', handler)
}
