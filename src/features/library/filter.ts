import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'

export const SCOPES = ['all', 'title', 'author', 'subject'] as const
export type Scope = (typeof SCOPES)[number]

export const FACETS = ['author', 'subject', 'language', 'format', 'project'] as const
export type Facet = (typeof FACETS)[number]

export type Criteria = {
  query: string
  scope: Scope
  selected: Record<Facet, string[]>
  /** Years as typed; only four digits filter. */
  from: string
  to: string
}

/** The value of "no author", "no subject" and "no language". */
export const NONE = ''

export const NO_CRITERIA: Criteria = {
  query: '',
  scope: 'all',
  selected: { author: [], subject: [], language: [], format: [], project: [] },
  from: '',
  to: '',
}

export const fold = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

// `pt`, `pt-BR` and `por` are the same language.
function primaryLanguage(code: string): string {
  try {
    return Intl.getCanonicalLocales(code.replace(/_/g, '-'))[0].split('-')[0]
  } catch {
    return code.toLowerCase()
  }
}

const VALUES: Record<Facet, (doc: LibraryDocument) => string[]> = {
  author: (doc) => [doc.author || NONE],
  subject: (doc) => (doc.subjects.length ? [...new Set(doc.subjects)] : [NONE]),
  language: (doc) => [doc.language ? primaryLanguage(doc.language) : NONE],
  format: (doc) => [doc.format],
  project: (doc) => (doc.project ? [doc.project] : []),
}

const FIELDS: Record<Scope, (doc: LibraryDocument) => (string | null)[]> = {
  all: (doc) => [doc.title, doc.name, doc.author, ...doc.subjects],
  title: (doc) => [doc.title, doc.name],
  author: (doc) => [doc.author],
  subject: (doc) => doc.subjects,
}

function matchesQuery(doc: LibraryDocument, { query, scope }: Criteria): boolean {
  const text = fold(FIELDS[scope](doc).join(' '))
  return fold(query)
    .split(/\s+/)
    .every((word) => text.includes(word))
}

export const yearOf = (text: string) => (/^\d{4}$/.test(text) ? Number(text) : null)

function matchesYears(doc: LibraryDocument, { from, to }: Criteria): boolean {
  const year = new Date(doc.documentDate ?? doc.modifiedAt).getFullYear()
  return year >= (yearOf(from) ?? -Infinity) && year <= (yearOf(to) ?? Infinity)
}

// `skip` leaves one facet out, to count its values under the other filters.
function matches(doc: LibraryDocument, criteria: Criteria, skip?: Facet): boolean {
  const facetMatches = (facet: Facet) => {
    const chosen = criteria.selected[facet]
    return facet === skip || !chosen.length || VALUES[facet](doc).some((value) => chosen.includes(value))
  }
  return matchesQuery(doc, criteria) && matchesYears(doc, criteria) && FACETS.every(facetMatches)
}

export function filterDocuments(documents: LibraryDocument[], criteria: Criteria): LibraryDocument[] {
  return documents.filter((doc) => matches(doc, criteria))
}

/** Each value of a facet with its count; a selected value stays listed at zero. */
export function facetCounts(documents: LibraryDocument[], criteria: Criteria, facet: Facet): Map<string, number> {
  const counts = new Map<string, number>(criteria.selected[facet].map((value) => [value, 0]))
  const found = documents.filter((doc) => matches(doc, criteria, facet))
  found.flatMap(VALUES[facet]).forEach((value) => counts.set(value, (counts.get(value) ?? 0) + 1))
  return counts
}

export function isFiltering({ query, selected, from, to }: Criteria): boolean {
  const hasYear = yearOf(from) !== null || yearOf(to) !== null
  return query.trim() !== '' || hasYear || FACETS.some((facet) => selected[facet].length > 0)
}
