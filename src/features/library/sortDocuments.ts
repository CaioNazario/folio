import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { documentYear } from './documentMeta'

export const SORT_ORDERS = ['recents', 'title', 'author', 'year'] as const
export type SortOrder = (typeof SORT_ORDERS)[number]

type Compare = (a: LibraryDocument, b: LibraryDocument) => number

const lastUse = ({ openedAt, modifiedAt }: LibraryDocument) => openedAt ?? modifiedAt

const byId: Compare = (a, b) => Number(a.id > b.id) - Number(a.id < b.id)

// A document without a year goes after every other.
const yearKey = (document: LibraryDocument) => documentYear(document) ?? Number.MIN_SAFE_INTEGER

// The orders of the library (Design/specs/04-home.md), in the alphabet of the
// interface language, with numbers by value. Ties of the recents stay as listed;
// the others end at the id, which a new listing does not move.
function comparators(language: string): Record<SortOrder, Compare> {
  const { compare } = new Intl.Collator(language, { numeric: true })
  const title: Compare = (a, b) => compare(a.title, b.title) || byId(a, b)
  const author: Compare = (a, b) => Number(!a.author) - Number(!b.author) || compare(a.author ?? '', b.author ?? '')
  return {
    recents: (a, b) => lastUse(b) - lastUse(a),
    title,
    author: (a, b) => author(a, b) || title(a, b),
    year: (a, b) => yearKey(b) - yearKey(a) || title(a, b),
  }
}

type Sorted = { key: string; documents: LibraryDocument[] }

const last = new WeakMap<LibraryDocument[], Sorted>()

/** `documents` in `order`, sorted again only when one of the three changes. */
export function sortedDocuments(documents: LibraryDocument[], order: SortOrder, language: string): LibraryDocument[] {
  const key = `${order}:${language}`
  const known = last.get(documents)
  if (known?.key === key) return known.documents
  const sorted = { key, documents: [...documents].sort(comparators(language)[order]) }
  last.set(documents, sorted)
  return sorted.documents
}
