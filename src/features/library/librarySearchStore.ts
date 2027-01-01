import type { LibraryScope } from '@/lib/bindings/LibraryScope'
import type { ModifiedPeriod } from '@/lib/bindings/ModifiedPeriod'
import { type Chosen, type Filter, NO_SEARCH, toggled } from './chosen'
import { type Found, librarySearcher } from './librarySearcher'

/** `chosen` follows each key; `found` is null without a search and until its first answer. */
export type SearchState = { chosen: Chosen; found: Found | null }

// Holds the state outside React, so that a key renders only who reads it.
function observable() {
  let state: SearchState = { chosen: NO_SEARCH, found: null }
  const listeners = new Set<() => void>()
  const publish = (change: Partial<SearchState>) => {
    state = { ...state, ...change }
    listeners.forEach((listener) => listener())
  }
  const subscribe = (listener: () => void) => {
    listeners.add(listener)
    return () => void listeners.delete(listener)
  }
  return { snapshot: () => state, publish, subscribe }
}

function newResults(snapshot: () => SearchState) {
  let taken: Chosen | null = null
  /** True once for each new search answered, and once when it is cleared. */
  return () => {
    const query = snapshot().found?.query ?? null
    if (taken === query) return false
    taken = query
    return true
  }
}

// What the reader chooses: it shows at once and is taken to the core.
function choices({ snapshot, publish }: ReturnType<typeof observable>, { typed, commit }: ReturnType<typeof librarySearcher>) {
  const choose = (change: Partial<Chosen>, ask = commit) => {
    const chosen = { ...snapshot().chosen, ...change }
    publish({ chosen })
    ask(chosen)
  }
  return {
    setText: (text: string) => choose({ text }, (chosen) => typed(chosen, text)),
    setYear: (end: 'yearFrom' | 'yearTo', year: string) => choose({ [end]: year }, (chosen) => typed(chosen, year)),
    setModified: (modified: ModifiedPeriod) => choose({ modified }),
    setScope: (scope: LibraryScope) => choose({ scope }),
    toggle: <F extends Filter>(filter: F, value: Chosen[F][number]) => choose(toggled(snapshot().chosen, filter, value)),
    clearText: () => choose({ text: '' }),
    /** Text and filters; where the text is looked for stays. */
    clear: () => choose({ ...NO_SEARCH, scope: snapshot().chosen.scope }),
  }
}

// The periods are counted from today: the core is asked again on another day.
function dayChanged({ snapshot }: ReturnType<typeof observable>, ask: () => void) {
  return () => {
    if (snapshot().chosen.modified !== 'any') ask()
  }
}

// A failed search shows as loading until it answers again.
function retrying({ snapshot, publish }: ReturnType<typeof observable>, ask: () => void) {
  return () => {
    const { found } = snapshot()
    if (found) publish({ found: { ...found, retrying: true } })
    ask()
  }
}

// The search of the library. It is kept while the Home is away.
export function librarySearchStore(language: () => string) {
  const state = observable()
  const { snapshot, publish, subscribe } = state
  const searcher = librarySearcher((next) => publish({ found: typeof next === 'function' ? next(snapshot().found) : next }), language)
  return {
    ...choices(state, searcher),
    snapshot,
    subscribe,
    takeNewResults: newResults(snapshot),
    retry: retrying(state, searcher.run),
    askAgain: searcher.run,
    dayChanged: dayChanged(state, searcher.run),
    listed: searcher.listed,
    stop: searcher.stop,
  }
}

export type LibrarySearchStore = ReturnType<typeof librarySearchStore>
