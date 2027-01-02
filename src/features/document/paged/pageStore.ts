import type { RefObject } from 'react'
import type { GoToPage, Pages } from './types'

// The page of the document on the stage, between the display that reports it and
// the field of the bar. A store, so that scrolling renders the field alone.
export type PageStore = {
  read: () => Pages | null
  subscribe: (listener: () => void) => () => void
  /** Null while there is no total to show (closed, loading, failed); a total
   * of 0 keeps the place of the field while the pages are coming. */
  publish: (pages: Pages | null) => void
  goToRef: RefObject<GoToPage | null>
}

export function createPageStore(): PageStore {
  let pages: Pages | null = null
  const listeners = new Set<() => void>()
  const subscribe = (listener: () => void) => {
    listeners.add(listener)
    return () => void listeners.delete(listener)
  }
  const publish = (next: Pages | null) => {
    pages = next
    listeners.forEach((listener) => listener())
  }
  return { read: () => pages, subscribe, publish, goToRef: { current: null } }
}
