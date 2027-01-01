import type { LibraryQuery } from '@/lib/bindings/LibraryQuery'

/** The filters of values of the Home (Design/specs/04-home.md, "Filtros"). */
export const FILTERS = ['authors', 'subjects', 'languages', 'formats', 'projects'] as const

export type Filter = (typeof FILTERS)[number]

/** What the reader chose of the query. */
export type Chosen = Pick<LibraryQuery, 'text' | 'scope' | Filter>

export const NO_SEARCH: Chosen = { text: '', scope: 'all', authors: [], subjects: [], languages: [], formats: [], projects: [] }

/** Whether anything narrows the library: a text or a filter. */
export const isNarrowed = (chosen: Chosen) => chosen.text.trim() !== '' || FILTERS.some((filter) => chosen[filter].length > 0)

/** What is sent to the core: a filter with nothing chosen is left out. */
export function asked(chosen: Chosen): Partial<LibraryQuery> {
  const query: Partial<LibraryQuery> = { ...chosen }
  FILTERS.filter((filter) => chosen[filter].length === 0).forEach((filter) => delete query[filter])
  return query
}

// Spaces around the text and the order the values were checked in change nothing
// of what is asked; without a text, neither does where it is looked for.
export function question(chosen: Chosen) {
  const text = chosen.text.trim()
  const sorted = FILTERS.map((filter) => [...chosen[filter]].sort())
  return JSON.stringify([text, text && chosen.scope, ...sorted])
}

/** `filter` with `value` checked, or unchecked if it was. */
export function toggled<F extends Filter>(chosen: Chosen, filter: F, value: Chosen[F][number]): Pick<Chosen, F> {
  const values: Chosen[F][number][] = chosen[filter]
  const next = values.includes(value) ? values.filter((one) => one !== value) : [...values, value]
  return { [filter]: next } as Pick<Chosen, F>
}
