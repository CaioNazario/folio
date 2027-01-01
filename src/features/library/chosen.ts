import type { LibraryQuery } from '@/lib/bindings/LibraryQuery'

/** The filters of values of the Home (Design/specs/04-home.md, "Filtros"). */
export const FILTERS = ['authors', 'subjects', 'languages', 'formats', 'projects'] as const

export type Filter = (typeof FILTERS)[number]

/** What the reader chose of the query; the years are kept as typed. */
export type Chosen = Pick<LibraryQuery, 'text' | 'scope' | 'modified' | Filter> & { yearFrom: string; yearTo: string }

export const NO_SEARCH: Chosen = {
  text: '',
  scope: 'all',
  authors: [],
  subjects: [],
  languages: [],
  formats: [],
  projects: [],
  modified: 'any',
  yearFrom: '',
  yearTo: '',
}

// Only four digits, the first not a zero, are a year: less is still being typed.
const yearOf = (typed: string) => (/^[1-9]\d{3}$/.test(typed) ? Number(typed) : undefined)

type Dates = Partial<{ modified: LibraryQuery['modified']; yearFrom: number; yearTo: number }>

/** The period and the years that narrow; what was left unchosen is absent. */
export function dates({ modified, yearFrom, yearTo }: Chosen): Dates {
  const [from, to] = [yearOf(yearFrom), yearOf(yearTo)]
  return {
    ...(modified !== 'any' && { modified }),
    ...(from !== undefined && { yearFrom: from }),
    ...(to !== undefined && { yearTo: to }),
  }
}

/** Whether anything narrows the library: a text, a filter or a date. */
export const isNarrowed = (chosen: Chosen) =>
  chosen.text.trim() !== '' || FILTERS.some((filter) => chosen[filter].length > 0) || Object.keys(dates(chosen)).length > 0

// The dates go as `dates` has them, not as chosen.
function undated(chosen: Chosen): Partial<LibraryQuery> {
  const query: Partial<Chosen> = { ...chosen }
  delete query.modified
  delete query.yearFrom
  delete query.yearTo
  return query as Partial<LibraryQuery>
}

/** What is sent to the core: a filter with nothing chosen is left out. */
export function asked(chosen: Chosen): Partial<LibraryQuery> {
  const query = { ...undated(chosen), ...dates(chosen) }
  FILTERS.filter((filter) => chosen[filter].length === 0).forEach((filter) => delete query[filter])
  return query
}

// Spaces around the text and the order the values were checked in change nothing
// of what is asked; without a text, neither does where it is looked for.
export function question(chosen: Chosen) {
  const text = chosen.text.trim()
  const sorted = FILTERS.map((filter) => [...chosen[filter]].sort())
  return JSON.stringify([text, text && chosen.scope, ...sorted, dates(chosen)])
}

/** `filter` with `value` checked, or unchecked if it was. */
export function toggled<F extends Filter>(chosen: Chosen, filter: F, value: Chosen[F][number]): Pick<Chosen, F> {
  const values: Chosen[F][number][] = chosen[filter]
  const next = values.includes(value) ? values.filter((one) => one !== value) : [...values, value]
  return { [filter]: next } as Pick<Chosen, F>
}
