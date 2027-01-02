import type { RefObject } from 'react'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import type { Format } from '@/lib/bindings/Format'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import type { ReadingPosition } from '@/lib/bindings/ReadingPosition'
import type { Pager } from './paged/types'

// View models the document view renders, mapped from the ts-rs bindings in
// documentData.ts.

export type DocumentFormat = Format

export type OpenDocument = {
  id: string
  name: string
  format: DocumentFormat
  /** Project and folders, outermost first; empty at the root. */
  folders: string[]
  /** Created by a conversion (badge "derivado"). */
  derived: boolean
  /** Formats this document can be converted to; empty when invalid. */
  conversions: DocumentFormat[]
  valid: boolean
  /** Opening needs a password (specs/04-documentos.md). */
  protected: boolean
  /** Where the reader stopped: a page (PDF) or a scroll fraction (MD, TXT). */
  position: ReadingPosition | null
  /** Pixels of an image, after the EXIF orientation; absent for other formats. */
  width?: number | null
  height?: number | null
}

export type StageContent =
  | { status: 'loading' }
  | { status: 'text'; text: string; truncated: boolean }
  | { status: 'html'; html: string; truncated: boolean }
  /** pdf.js takes these bytes; the display keeps its own copy only in development. */
  | { status: 'pdf'; bytes: ArrayBuffer }
  | { status: 'docx'; bytes: ArrayBuffer }
  /** A document with no content to show (an ODT whose composed PDF has no bytes). */
  | { status: 'empty' }
  /** A JPEG or PNG; the pixels are null when the header could not be read. */
  | { status: 'image'; bytes: ArrayBuffer; width: number | null; height: number | null }
  /** Above the pixel limit the core opens, in megapixels. */
  | { status: 'imageTooLarge'; maxMegapixels: number }
  /** A spreadsheet above the cell limit as a whole (an ODS): no sheet opens. */
  | { status: 'sheetTooLarge'; maxCells: number }
  /** A password-protected ODS, which the core cannot decrypt. */
  | { status: 'unsupportedProtection' }
  /** A protected DOCX or XLSX: the core needs the password; `wrong` after one was rejected. */
  | { status: 'password'; wrong: boolean }
  | { status: 'invalid' }
  /** A CSV or TSV, opened in the core (specs/12-tabelas.md). */
  | { status: 'table'; id: string; info: TableInfo }
  /** An EPUB, opened in the core (specs/14-epub.md). */
  | { status: 'epub'; id: string; book: EpubBook }
  /** An EPUB with DRM: the core cannot open it. */
  | { status: 'drm' }
  /** A valid format the stage has no display for here (a CSV of the inbox). */
  | { status: 'notDisplayable' }
  /** The file is above the size the core reads; `limit` is that size, in bytes. */
  | { status: 'tooLarge'; limit: number }
  | { status: 'notFound' }
  | { status: 'failed' }

export type DocumentActions = {
  /** Leaves the document: for the Home, or for the inbox from a preview. */
  onBack: () => void
  onConvert: (format: DocumentFormat) => void
  onRename: () => void
  onShowInFolder: () => void
  onCopyFile: () => void
  onProperties: () => void
  onTrash: () => void
  onRetry: () => void
  /** A link clicked inside the document; the core decides what it is. */
  onLink: (href: string) => void
  /** The password for a protected DOCX: the bytes are asked again with it. */
  onPassword: (password: string) => void
}

// How the stage reads and reports where the reader is (specs/07-reader.md,
// "Posição"), and what the page keys move.
export type Reading = {
  /** Where to open: where the reader stopped. */
  start: ReadingPosition | null
  onPosition: (position: ReadingPosition) => void
  /** The scrolling page of MD and TXT. */
  pageRef: RefObject<HTMLElement | null>
  /** The pages of a PDF, while one is shown. */
  pagerRef: RefObject<Pager | null>
  /** "Ajustar ao conteúdo" of a PDF, while one is shown. */
}
