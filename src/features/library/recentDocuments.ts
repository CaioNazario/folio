import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'

const SHOWN = 3

/** The documents opened last, from the latest (Design/specs/04-home.md, "Continuar lendo"). */
export function recentDocuments(documents: LibraryDocument[]): LibraryDocument[] {
  const opened = documents.filter((document) => document.openedAt !== null)
  return opened.sort((a, b) => (b.openedAt ?? 0) - (a.openedAt ?? 0)).slice(0, SHOWN)
}
