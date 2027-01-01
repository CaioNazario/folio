import type { Dispatch, SetStateAction } from 'react'
import type { FilterCounts } from '@/lib/bindings/FilterCounts'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { queryLibrary } from './api'
import { throttle } from './coalesce'
import { heldQueue } from './heldQueue'
import type { ScrollStillness } from './scrollStillness'

/** `documents` is null until the first answer; a later failure keeps them. */
export type Listing = { documents: LibraryDocument[] | null; counts?: FilterCounts; failed: boolean; scanning: boolean }

const SCAN_REFRESH_MS = 1000

/** Told of each answer to the list, with the language codes it counted. */
export type Heard = (languages?: string[]) => void

// The list as it came, and the language codes it counted.
const answer = () =>
  queryLibrary().then(
    ({ documents, counts }) => ({ languages: counts?.languages.map(({ value }) => value), listing: { documents, counts, failed: false } }),
    () => ({ languages: undefined, listing: { failed: true } as Partial<Listing> }),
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

// The query, noting whether a scan had ended when it was asked for.
const asking = (over: () => boolean) => () => {
  const ended = over()
  return answer().then((answered) => ({ ...answered, ended }))
}

// Draws an answer, and says whether a list is on screen with it. A scan ends
// with an answer asked for after it ended, unless another one started since.
function showing(set: Dispatch<SetStateAction<Listing>>, heard: Heard, over: () => boolean) {
  return ({ listing, languages, ended }: Awaited<ReturnType<ReturnType<typeof asking>>>) => {
    const done = ended && over()
    // A search on screen is asked again only now, after the wait.
    heard(languages)
    set((old) => changed(old, { ...old, ...listing, scanning: old.scanning && !done }))
    return Boolean(listing.documents?.length)
  }
}

// Asks for the list: on request, and while a scan of the workspace runs, as it
// finds documents. A scan counts as running from its first notice of progress
// until an answer asked for after it ended.
export function libraryLoader(set: Dispatch<SetStateAction<Listing>>, heard: Heard, stillness: ScrollStillness) {
  let over = false
  const isOver = () => over
  const { request: refresh, stop: drop } = heldQueue(stillness, asking(isOver), showing(set, heard, isOver))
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
  const stop = () => (paced.cancel(), drop())
  return { refresh, progressed, finished, stop }
}

export type LibraryLoader = ReturnType<typeof libraryLoader>
