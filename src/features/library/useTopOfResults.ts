import { type RefObject, useLayoutEffect } from 'react'
import { type KeptPlace, NEW_PLACE } from './gridPlace'
import { useSearchActions } from './librarySearch-context'
import type { Found } from './librarySearcher'
import { tellPlaced } from './placedScroll'

// New results are read from their start; coming back to the same ones keeps the
// place. As in `useKeptPlace`, the grid hears of the scroll at once.
export function useTopOfResults(scrollerRef: RefObject<HTMLElement | null>, keptRef: RefObject<KeptPlace>, found: Found | null) {
  const { takeNewResults } = useSearchActions()
  useLayoutEffect(() => {
    if (!takeNewResults() || !scrollerRef.current) return
    keptRef.current = NEW_PLACE
    const before = scrollerRef.current.scrollTop
    scrollerRef.current.scrollTop = 0
    tellPlaced(scrollerRef.current, before !== 0)
  }, [takeNewResults, scrollerRef, keptRef, found])
}
