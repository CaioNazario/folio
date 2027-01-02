import { useCallback, useLayoutEffect, useRef, useState } from 'react'
import type { PageMove } from '@/features/document/pageScroll'
import { type Geometry, pageCount, pageOfFraction } from './geometry'
import { anchorPage, clearPage, showPage } from './pagedView'
import { atBottom, scrollScreen, scrollToAnchor, scrollToFraction } from './scrolledView'
import { scrollFraction } from '@/features/document/stageRoom'
import type { Target } from './target'
import type { Want } from './useEpubSession'
import type { Mounted } from './useBookShadow'

export type Edge = 'next' | 'previous'
export type ChapterView = {
  page: number
  pages: number
  /** Moves inside the chapter; at its ends, says which neighbour chapter is next. */
  move: (move: PageMove) => Edge | null
  /** Shows a page (from 1) of a paginated chapter. */
  goTo: (page: number) => void
  /** Applies the target again (an anchor of this chapter, a new size). */
  apply: () => void
  /** The scroller reported a new scroll fraction (scrolled flow). */
  scrolled: (fraction: number) => void
  /** The chapter changed its length under the reader, who stays where they are. */
  keepPlace: () => void
}

type ViewOptions = {
  paginated: boolean
  /** A fixed-layout chapter: one page, drawn by the stage's scale. */
  fixed: boolean
  mounted: Mounted | null
  /** The chapter of the session; `mounted` is the previous one until it loads. */
  chapter: number
  geometry: Geometry
  layout: number
  /** The chosen fonts: a change breaks the chapter into pages again. */
  fonts: string
  scroller: HTMLElement | null
  want: Want
  report: (fraction: number) => void
}

function pageFor(want: Target, mounted: Mounted, pages: number, geometry: Geometry): number {
  if (want.kind === 'end') return pages - 1
  if (want.kind === 'anchor') return anchorPage(mounted.content, want.id, pages, geometry)
  return pageOfFraction(want.fraction, pages)
}

// Lays out the chapter in columns and shows the page `want` points at.
function layoutPaged({ mounted, geometry, want, report }: ViewOptions, set: (view: { page: number; pages: number }) => void) {
  if (!mounted) return set({ page: 0, pages: 1 })
  const pages = pageCount(mounted.content.scrollWidth, geometry)
  const page = pageFor(want.get(), mounted, pages, geometry)
  showPage(mounted.content, page, geometry)
  set({ page, pages })
  report(page / pages)
}

// A fixed page is the whole chapter: nothing to paginate; the position is its start.
function layoutFixed({ report }: ViewOptions, set: (view: { page: number; pages: number }) => void) {
  set({ page: 0, pages: 1 })
  report(0)
}

function layoutScrolled({ mounted, scroller, want }: ViewOptions) {
  const target = want.get()
  if (!mounted || !scroller) return
  clearPage(mounted.content)
  if (target.kind === 'anchor') scrollToAnchor(scroller, mounted.content, target.id)
  else scrollToFraction(scroller, target.kind === 'end' ? 1 : target.fraction)
}

// The target belongs to the chapter being loaded, not to the one on the page.
const stale = ({ mounted, chapter }: ViewOptions) => mounted !== null && mounted.chapter !== chapter

// While the next chapter loads, the one on the page is only redrawn where it is:
// the target and the saved position are no longer about it.
function redraw({ mounted, fixed, paginated, geometry }: ViewOptions, page: number, set: (view: { page: number; pages: number }) => void) {
  if (!mounted || fixed) return
  if (!paginated) return clearPage(mounted.content)
  const pages = pageCount(mounted.content.scrollWidth, geometry)
  const shown = Math.min(page, pages - 1)
  showPage(mounted.content, shown, geometry)
  set({ page: shown, pages })
}

function useApply(options: ViewOptions, page: number, set: (view: { page: number; pages: number }) => void) {
  const latest = useRef({ options, page })
  useLayoutEffect(() => {
    latest.current = { options, page }
  })
  return useCallback(() => {
    const { options, page } = latest.current
    if (stale(options)) return redraw(options, page, set)
    if (options.fixed) return layoutFixed(options, set)
    return options.paginated ? layoutPaged(options, set) : layoutScrolled(options)
  }, [set])
}

// The page is kept as the fraction of the chapter where it starts.
function wantPage(page: number, pages: number, { want }: ViewOptions, apply: () => void) {
  want.set({ kind: 'fraction', fraction: page / pages })
  apply()
}

function goToPage(page: number, pages: number, options: ViewOptions, apply: () => void) {
  if (!stale(options)) wantPage(page - 1, pages, options, apply)
}

function pagedMove(view: { page: number; pages: number }, move: PageMove, options: ViewOptions, apply: () => void): Edge | null {
  const target = { next: view.page + 1, previous: view.page - 1, first: 0, last: view.pages - 1 }[move]
  if (target >= view.pages) return 'next'
  if (target < 0) return 'previous'
  wantPage(target, view.pages, options, apply)
  return null
}

// One page per chapter: turning goes to the neighbour chapter.
function fixedMove(move: PageMove): Edge | null {
  if (move === 'next') return 'next'
  return move === 'previous' ? 'previous' : null
}

function scrolledMove(scroller: HTMLElement | null, move: PageMove): Edge | null {
  if (!scroller) return null
  if (move === 'next' && atBottom(scroller)) return 'next'
  if (move === 'previous' && scroller.scrollTop <= 0) return 'previous'
  if (move === 'first' || move === 'last') scrollToFraction(scroller, move === 'first' ? 0 : 1)
  else scrollScreen(scroller, move === 'next' ? 1 : -1)
  return null
}

// Text opened or closed by the reader moves nothing before it: paginated, the
// page stays; scrolled, the scroll stays and only its fraction changes.
function keepPlace(page: number, options: ViewOptions, view: Pick<ChapterView, 'apply' | 'scrolled'>) {
  const { fixed, paginated, mounted, geometry, scroller } = options
  if (fixed || !mounted || stale(options)) return
  if (!paginated) return scroller && view.scrolled(scrollFraction(scroller))
  const pages = pageCount(mounted.content.scrollWidth, geometry)
  wantPage(Math.min(page, pages - 1), pages, options, view.apply)
}

// A web font a new choice asks for arrives after the first pass. Leaving the
// book cancels it: off the screen, the chapter would report the start.
function useApplyOnFontsReady(apply: () => void, fonts: string) {
  useLayoutEffect(() => {
    let current = true
    const applyIfOpen = () => {
      if (current) apply()
    }
    document.fonts?.ready.then(applyIfOpen)
    return () => {
      current = false
    }
  }, [apply, fonts])
}

// The reader changed the size, the zoom, the flow or the fonts of the chapter
// they were reading in pages. Images that arrive late change none of them.
function recomposed(before: ViewOptions, now: ViewOptions) {
  const sameChapter = before.mounted !== null && before.mounted === now.mounted && !stale(now)
  return sameChapter && before.paginated && (before.geometry !== now.geometry || before.fonts !== now.fonts)
}

// A chapter entered from its end stays on its last page while it settles. Once
// recomposed, what stays is the page on screen: the new last one is further on.
function useKeepEnteredPage(options: ViewOptions, { page, pages }: { page: number; pages: number }) {
  const last = useRef(options)
  useLayoutEffect(() => {
    const before = last.current
    last.current = options
    if (options.want.get().kind !== 'end' || !recomposed(before, options)) return
    options.want.set({ kind: 'fraction', fraction: page / pages })
  })
}

export function useChapterView(options: ViewOptions): ChapterView {
  const [view, setView] = useState({ page: 0, pages: 1 })
  const apply = useApply(options, view.page, useCallback((next: typeof view) => setView((now) => (now.page === next.page && now.pages === next.pages ? now : next)), []))
  useKeepEnteredPage(options, view) // before the pass that applies the target
  useLayoutEffect(apply, [apply, options.mounted, options.geometry, options.layout, options.paginated, options.fixed, options.fonts])
  useApplyOnFontsReady(apply, options.fonts)
  const move = (value: PageMove): Edge | null => {
    if (stale(options)) return null // its ends are not the ends of the session's chapter
    if (options.fixed) return fixedMove(value)
    if (!options.paginated) return scrolledMove(options.scroller, value)
    return pagedMove(view, value, options, apply)
  }
  const scrolled = (fraction: number) => {
    if (!stale(options)) options.want.set({ kind: 'fraction', fraction })
    options.report(fraction)
  }
  return { ...view, move, goTo: (target) => goToPage(target, view.pages, options, apply), apply, scrolled, keepPlace: () => keepPlace(view.page, options, { apply, scrolled }) }
}
