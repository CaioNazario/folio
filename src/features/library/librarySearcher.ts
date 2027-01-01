import type { Dispatch, SetStateAction } from 'react'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { LibraryQuery } from '@/lib/bindings/LibraryQuery'
import { queryLibrary } from './api'
import { coalesce } from './coalesce'
import { languageNames } from './languageNames'
import { sameDocuments } from './libraryLoader'

/** What the reader chose of the query. */
export type Chosen = Pick<LibraryQuery, 'text' | 'scope'>

/**
 * The answer to a search; `documents` is null when it could not be listed, and
 * `retrying` while it is asked for again at the reader's request.
 */
export type Found = { query: Chosen; documents: LibraryDocument[] | null; retrying?: boolean }

export const NO_SEARCH: Chosen = { text: '', scope: 'all' }

export const isSearch = ({ text }: Chosen) => text.trim() !== ''

const TYPING_PAUSE_MS = 150

// Spaces around the text change nothing of what is asked.
const question = (chosen: Chosen) => JSON.stringify({ ...chosen, text: chosen.text.trim() })

// A failure keeps what the same search had found.
function answered(old: Found | null, query: Chosen, documents: LibraryDocument[] | null): Found {
  if (old?.query !== query || old.retrying) return { query, documents }
  if (documents === null || sameDocuments(old.documents, documents)) return old
  return { query, documents }
}

type Setter = Dispatch<SetStateAction<Found | null>>

/** `codes` is undefined until the whole library has told its languages. */
type State = { wanted: Chosen | null; codes?: string[] }

// The names of the language scope need the codes of the whole library, as an
// answer to a search only counts those of what it found. A search changed while
// they were being asked for is not asked.
async function ask(state: State, query: Chosen, language: () => string) {
  if (query.scope !== 'language') return (await queryLibrary(query)).documents
  state.codes ??= (await queryLibrary()).counts?.languages.map(({ value }) => value) ?? []
  if (state.wanted !== query) return null
  return (await queryLibrary({ ...query, languageNames: languageNames(state.codes, language()) })).documents
}

// The search to ask for; one call at a time, and an answer to a search that was
// changed or cleared meanwhile is dropped.
function asking(set: Setter, language: () => string) {
  const state: State = { wanted: null }
  const run = coalesce(async () => {
    const query = state.wanted
    if (!query) return
    const documents = await ask(state, query, language).catch(() => null)
    if (state.wanted === query) set((old) => answered(old, query, documents))
  })
  return { state, run }
}

// What was typed waits for a pause; only the last of it is asked for.
function pausing(commit: (chosen: Chosen) => void) {
  let timer: ReturnType<typeof setTimeout> | undefined
  const stop = () => clearTimeout(timer)
  const typed = (chosen: Chosen) => {
    stop()
    if (!isSearch(chosen)) return commit(chosen)
    timer = setTimeout(() => commit(chosen), TYPING_PAUSE_MS)
  }
  return { typed, stop }
}

// Asks for the documents of the search that is on.
export function librarySearcher(set: Setter, language: () => string) {
  const { state, run } = asking(set, language)
  /** Asks at once, unless it is what is asked already; without text there is no search. */
  const commit = (chosen: Chosen) => {
    pause.stop()
    if (state.wanted && isSearch(chosen) && question(state.wanted) === question(chosen)) return
    state.wanted = isSearch(chosen) ? { ...chosen } : null
    if (!state.wanted) return set(null)
    run()
  }
  const pause = pausing(commit)
  /** The list was asked for again: what changed it changes the results too. */
  const listed = (languages?: string[]) => {
    state.codes = languages ?? state.codes
    run()
  }
  return { commit, typed: pause.typed, run, stop: pause.stop, listed }
}
