import type { Dispatch, SetStateAction } from 'react'
import type { FilterCounts } from '@/lib/bindings/FilterCounts'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { queryLibrary } from './api'
import { coalesce, throttle } from './coalesce'

/** `documents` is null until the first answer; a later failure keeps them. */
export type Listing = { documents: LibraryDocument[] | null; counts?: FilterCounts; failed: boolean; scanning: boolean }

const SCAN_REFRESH_MS = 1000

/** Told of each answer to the list, with the language codes it counted. */
export type Heard = (languages?: string[]) => void

const answer = (heard: Heard) =>
  queryLibrary().then(
    ({ documents, counts }) => {
      heard(counts?.languages.map(({ value }) => value))
      return { documents, counts, failed: false }
    },
    () => {
      heard()
      return { failed: true }
    },
  )

// Compared one by one, to leave at the first difference.
export function sameDocuments(old: Listing['documents'], next: Listing['documents']) {
  if (old === next) return true
  if (old?.length !== next?.length) return false
  return !!old?.every((document, at) => JSON.stringify(document) === JSON.stringify(next?.[at]))
}

// An answer that changes nothing keeps the listing: the whole window renders
// for a new one.
function changed(old: Listing, next: Listing) {
  if (old.failed !== next.failed || old.scanning !== next.scanning) return next
  return sameDocuments(old.documents, next.documents) ? old : next
}

// Asks for the list: on request, and while a scan of the workspace runs, as it
// finds documents. A scan counts as running from its first notice of progress
// until an answer asked for after it ended.
export function libraryLoader(set: Dispatch<SetStateAction<Listing>>, heard: Heard) {
  let over = false
  const refresh = coalesce(async () => {
    const last = over
    const next = await answer(heard)
    set((old) => changed(old, { ...old, ...next, scanning: old.scanning && !last }))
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
