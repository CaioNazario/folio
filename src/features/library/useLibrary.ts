import { useCallback, useEffect, useRef, useState } from 'react'
import { onScanFinished, onScanProgress } from '@/features/workspace/api'
import { onLibraryChanged } from './api'
import { type Heard, type Listing, type LibraryLoader, libraryLoader } from './libraryLoader'
import { type KeptPlace, NEW_PLACE } from './gridPlace'
import { type ScrollStillness, scrollStillness } from './scrollStillness'
import { useSearchStore } from './useSearchStore'

function watch({ refresh, progressed, finished, stop }: LibraryLoader) {
  const changed = onLibraryChanged(refresh)
  // What changed while the listener was being registered was not heard.
  void changed.then(() => refresh())
  // The end of a scan first: no progress may be heard without its end.
  const listeners = [changed, onScanFinished(finished), onScanProgress(progressed)]
  return () => {
    stop()
    listeners.forEach((listener) => void listener.then((unlisten) => unlisten()))
  }
}

function useListing(heard: Heard, stillness: ScrollStillness) {
  const [listing, setListing] = useState<Listing>({ documents: null, failed: false, scanning: false })
  const [loader] = useState(() => libraryLoader(setListing, heard, stillness))
  const retry = useCallback(() => {
    setListing((old) => ({ ...old, failed: false }))
    loader.refresh()
  }, [loader])
  useEffect(() => watch(loader), [loader])
  useEffect(() => stillness.watch(), [stillness])
  return { ...listing, refresh: loader.refresh, retry }
}

// The documents of the library, kept while the Home is away so that coming
// back shows them at once, where the reader had scrolled to.
// The search is listed apart, as the covers and "Continuar lendo" need every
// document.
export function useLibrary() {
  const search = useSearchStore()
  const [stillness] = useState(scrollStillness)
  const listing = useListing(search.listed, stillness)
  const scroll = useRef<KeptPlace>(NEW_PLACE)
  return { ...listing, scroll, search }
}

/** The whole library; the search over it is read with `useSearchValue`. */
export type Library = Omit<ReturnType<typeof useLibrary>, 'search'>
