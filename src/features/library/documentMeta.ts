import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { useFormat } from '@/lib/i18n/useFormat'

// What follows the format of a document: how far it was read or, without that,
// its year, as the year filter reads it (specs/17-biblioteca.md).
export function documentMeta({ progress, documentDate, modifiedAt }: LibraryDocument, format: ReturnType<typeof useFormat>): string {
  if (progress !== null) return format.percent(progress)
  if (documentDate !== null) return format.year(new Date(documentDate), 'UTC')
  return format.year(new Date(modifiedAt))
}
