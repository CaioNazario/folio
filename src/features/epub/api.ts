import { invoke } from '@tauri-apps/api/core'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import type { EpubChapter } from '@/lib/bindings/EpubChapter'

// Opens the book in the core: chapters, table of contents and the saved
// position (specs/14-epub.md, "Commands"). A book with DRM answers `DrmProtected`.
export function openEpub(id: string): Promise<EpubBook> {
  return invoke<EpubBook>('open_epub', { id })
}

// One chapter ready for the stage; `chapter` counts from 1.
export function epubChapter(id: string, chapter: number): Promise<EpubChapter> {
  return invoke<EpubChapter>('epub_chapter', { id, chapter })
}

// Lets the book's package go; called when the document closes.
export function closeEpub(id: string): Promise<void> {
  return invoke('close_epub', { id })
}
