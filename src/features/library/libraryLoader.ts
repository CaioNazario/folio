import type { Dispatch, SetStateAction } from 'react'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { queryLibrary } from './api'
import { coalesce, throttle } from './coalesce'

/** `documents` is null until the first answer; a later failure keeps them. */
export type Listing = { documents: LibraryDocument[] | null; failed: boolean; scanning: boolean }

const SCAN_REFRESH_MS = 1000

const answer = () =>
  queryLibrary().then(
    ({ documents }) => ({ documents, failed: false }),
    () => ({ failed: true }),
  )

// Asks for the list: on request, and while a scan of the workspace runs, as it
// finds documents. A scan counts as running from its first notice of progress
// until an answer asked for after it ended.
export function libraryLoader(set: Dispatch<SetStateAction<Listing>>) {
  let over = false
  const refresh = coalesce(async () => {
    const last = over
    const next = await answer()
    set((old) => ({ ...old, ...next, scanning: old.scanning && !last }))
  })
  const paced = throttle(refresh, SCAN_REFRESH_MS)
  const progressed = () => {
    over = false
    set((old) => (old.scanning ? old : { ...old, scanning: true }))
    paced.request()
  }
  const finished = () => {
    over = true
    paced.cancel()
    refresh()
  }
  return { refresh, progressed, finished, stop: paced.cancel }
}

export type LibraryLoader = ReturnType<typeof libraryLoader>
