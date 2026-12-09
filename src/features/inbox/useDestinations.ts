import { useCallback, useState } from 'react'
import { useReportError } from '@/lib/useReportError'
import { getDestinations, getLastDestination } from './api'
import { findDestination, toDestinations } from './inboxData'
import type { Destination } from './types'

type Destinations = { all: Destination[]; last: Destination | null }

// The projects and folders of "Mover para…", with the last one used, read
// each time the menu opens: the tree may have changed since.
export function useDestinations() {
  const report = useReportError()
  const [destinations, setDestinations] = useState<Destinations>({ all: [], last: null })
  const load = useCallback(
    () =>
      Promise.all([getDestinations(), getLastDestination()])
        .then(([entries, last]) => {
          const all = toDestinations(entries)
          setDestinations({ all, last: findDestination(all, last) })
        })
        .catch(report),
    [report],
  )
  return { ...destinations, load }
}
