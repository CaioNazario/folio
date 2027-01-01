import { useCallback, useEffect, useRef, useState } from 'react'
import { onScanFinished, onScanProgress } from '@/features/workspace/api'
import { onLibraryChanged } from './api'
import { type Listing, type LibraryLoader, libraryLoader } from './libraryLoader'
import { type KeptPlace, NEW_PLACE } from './gridPlace'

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

function useListing() {
  const [listing, setListing] = useState<Listing>({ documents: null, failed: false, scanning: false })
  const [loader] = useState(() => libraryLoader(setListing))
  const retry = useCallback(() => {
    setListing((old) => ({ ...old, failed: false }))
    loader.refresh()
  }, [loader])
  useEffect(() => watch(loader), [loader])
  return { ...listing, refresh: loader.refresh, retry }
}

// The documents of the library, kept while the Home is away so that coming
// back shows them at once, where the reader had scrolled to.
export function useLibrary() {
  const listing = useListing()
  const scroll = useRef<KeptPlace>(NEW_PLACE)
  return { ...listing, scroll }
}

export type Library = ReturnType<typeof useLibrary>
