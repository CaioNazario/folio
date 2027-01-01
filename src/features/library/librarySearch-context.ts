import { createContext, useContext, useSyncExternalStore } from 'react'
import { librarySearchStore, type SearchState } from './librarySearchStore'

export const LibrarySearchContext = createContext(librarySearchStore(() => 'en'))

/** What to do with the search; reading it renders nothing again. */
export const useSearchActions = () => useContext(LibrarySearchContext)

/** Renders again only when what `select` returns changes. */
export function useSearchValue<T>(select: (state: SearchState) => T): T {
  const store = useContext(LibrarySearchContext)
  return useSyncExternalStore(store.subscribe, () => select(store.snapshot()))
}
