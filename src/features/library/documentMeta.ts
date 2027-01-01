import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { useFormat } from '@/lib/i18n/useFormat'

type Dated = { date: Date; timeZone?: 'UTC' }

// The declared date, read in UTC, or else the change. A file system can give a
// time past what a Date holds: such a document has no year.
function dated({ documentDate, modifiedAt }: LibraryDocument): Dated | null {
  const found: Dated = documentDate !== null ? { date: new Date(documentDate), timeZone: 'UTC' } : { date: new Date(modifiedAt) }
  return Number.isNaN(found.date.getTime()) ? null : found
}

/** The year of a document, as the year filter reads it (specs/17-biblioteca.md). */
export function documentYear(document: LibraryDocument): number | null {
  const found = dated(document)
  if (found === null) return null
  return found.timeZone ? found.date.getUTCFullYear() : found.date.getFullYear()
}

// The same year, written.
export function yearLabel(document: LibraryDocument, format: ReturnType<typeof useFormat>): string | null {
  const found = dated(document)
  return found && format.year(found.date, found.timeZone)
}

// What follows the format of a document in the grid: how far it was read or,
// without that, its year.
export function documentMeta(document: LibraryDocument, format: ReturnType<typeof useFormat>): string | null {
  return document.progress !== null ? format.readingProgress(document.progress) : yearLabel(document, format)
}
