import type { Dispatch, SetStateAction } from 'react'
import type { FilterCounts } from '@/lib/bindings/FilterCounts'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { LibraryResult } from '@/lib/bindings/LibraryResult'
import { queryLibrary } from './api'
import { asked, type Chosen, isNarrowed, question } from './chosen'
import { coalesce } from './coalesce'
import { languageNames } from './languageNames'
import { sameDocuments } from './libraryLoader'

/**
 * The answer to a search; `documents` is null when it could not be listed, and
 * `retrying` while it is asked for again at the reader's request. `counts` are
 * those of the last answer that had them.
 */
export type Found = { query: Chosen; documents: LibraryDocument[] | null; counts?: FilterCounts; retrying?: boolean }

const TYPING_PAUSE_MS = 150

// A failure keeps what the same search had found. Documents that did not change
// are kept as they were, so that they are not sorted again.
function answered(old: Found | null, query: Chosen, result: LibraryResult | null): Found {
  const documents = result?.documents ?? null
  const counts = result?.counts ?? old?.counts
  if (old?.query !== query || old.retrying) return { query, documents, counts }
  if (!result) return old
  if (!sameDocuments(old.documents, documents)) return { query, documents, counts }
  return JSON.stringify(old.counts) === JSON.stringify(counts) ? old : { ...old, counts }
}

type Setter = Dispatch<SetStateAction<Found | null>>

/** `codes` is undefined until the whole library has told its languages. */
type State = { wanted: Chosen | null; codes?: string[] }

// The names of the language scope need the codes of the whole library, as an
// answer to a search only counts those of what it found. A search changed while
// they were being asked for is not asked.
async function ask(state: State, query: Chosen, language: () => string) {
  if (query.scope !== 'language' || query.text.trim() === '') return queryLibrary(asked(query))
  state.codes ??= (await queryLibrary()).counts?.languages.map(({ value }) => value) ?? []
  if (state.wanted !== query) return null
  return queryLibrary({ ...asked(query), languageNames: languageNames(state.codes, language()) })
}

// The search to ask for; one call at a time, and an answer to a search that was
// changed or cleared meanwhile is dropped.
function asking(set: Setter, language: () => string) {
  const state: State = { wanted: null }
  const run = coalesce(async () => {
    const query = state.wanted
    if (!query) return
    const result = await ask(state, query, language).catch(() => null)
    if (state.wanted === query) set((old) => answered(old, query, result))
  })
  return { state, run }
}

// What was typed waits for a pause; only the last of it is asked for. A field
// left empty does not wait.
function pausing(commit: (chosen: Chosen) => void) {
  let timer: ReturnType<typeof setTimeout> | undefined
  const stop = () => clearTimeout(timer)
  const typed = (chosen: Chosen, field: string) => {
    stop()
    if (field.trim() === '') return commit(chosen)
    timer = setTimeout(() => commit(chosen), TYPING_PAUSE_MS)
  }
  return { typed, stop }
}

// Asks for the documents of the search and the filters that are on.
export function librarySearcher(set: Setter, language: () => string) {
  const { state, run } = asking(set, language)
  /** Asks at once, unless it is what is asked already; with nothing chosen there is no search. */
  const commit = (chosen: Chosen) => {
    pause.stop()
    if (state.wanted && isNarrowed(chosen) && question(state.wanted) === question(chosen)) return
    state.wanted = isNarrowed(chosen) ? { ...chosen } : null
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
