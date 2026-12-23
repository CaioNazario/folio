import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'

export const SORTS = ['recent', 'title', 'author'] as const
export type Sort = (typeof SORTS)[number]

const CONTINUE_LIMIT = 3

const lastUse = (doc: LibraryDocument) => doc.openedAt ?? doc.modifiedAt

// Documents without an author go last.
function byAuthor(a: LibraryDocument, b: LibraryDocument, language: string): number {
  if (!a.author || !b.author) return Number(!a.author) - Number(!b.author)
  return a.author.localeCompare(b.author, language)
}

export function sortDocuments(documents: LibraryDocument[], sort: Sort, language: string): LibraryDocument[] {
  const byTitle = (a: LibraryDocument, b: LibraryDocument) => a.title.localeCompare(b.title, language)
  const compare = {
    recent: (a: LibraryDocument, b: LibraryDocument) => lastUse(b) - lastUse(a),
    title: byTitle,
    author: (a: LibraryDocument, b: LibraryDocument) => byAuthor(a, b, language) || byTitle(a, b),
  }[sort]
  return [...documents].sort(compare)
}

/** The documents opened last, newest first. */
export function continueReading(documents: LibraryDocument[]): LibraryDocument[] {
  const opened = documents.filter((doc) => doc.openedAt !== null)
  return opened.sort((a, b) => lastUse(b) - lastUse(a)).slice(0, CONTINUE_LIMIT)
}
