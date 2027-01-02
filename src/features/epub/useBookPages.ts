import { useImperativeHandle, useLayoutEffect, useState } from 'react'
import { createPageStore, type PageStore } from '@/features/document/paged/pageStore'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { START } from './target'
import type { EpubReader } from './useEpubReader'

// A chapter on its way, not one that failed to open.
const coming = ({ shown, loaded, session }: EpubReader) => !shown && !(loaded?.chapter === session.chapter && loaded.data === null)

// The page and the total the field shows: of the chapter in pages, or of a book
// that is all fixed-layout. None while scrolled or on a fixed page; zeros while
// a chapter is coming, so that the field keeps its place without the last numbers.
function shownPage(epub: EpubReader, chapters: EpubBook['chapters'], allFixed: boolean): [number, number] | null {
  const { settings, session, page, shown, view } = epub
  if (allFixed) return [session.chapter, chapters.length]
  // A fixed page has no field, also on its way: its layout is known from the start.
  if (settings.reading.flow !== 'paginated' || chapters[session.chapter - 1]?.layout === 'Fixed') return null
  if (coming(epub)) return [0, 0]
  return shown && page === null ? [view.page + 1, view.pages] : null
}

// The pages of a book for the field of the bar, in a store of its own: they are
// not the reading position, and they leave with the book.
export function useBookPages(epub: EpubReader, chapters: EpubBook['chapters'], allFixed: boolean): PageStore {
  const [store] = useState(createPageStore)
  const [current, total] = shownPage(epub, chapters, allFixed) ?? []
  useImperativeHandle(store.goToRef, () => (allFixed ? (page) => epub.navigation.go(page, START) : epub.view.goTo))
  useLayoutEffect(() => store.publish(current === undefined || total === undefined ? null : { current, total }), [store, current, total])
  return store
}
