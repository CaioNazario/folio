import { renderAsync } from 'docx-preview'
import type { PageMove } from '../pageScroll'
import { fillsStage } from '../paged/fill'
import { type PageStart, resolvePageStart } from '../paged/pageStart'
import type { OpenPaged, PagedEvents } from '../paged/types'
import { watchSize } from '../paged/watchSize'
import { revokeBlobUrls } from './blobUrls'
import { baseScale } from '../paged/pageFit'
import { fitStageEnd } from '../useOverflows'
import { declaredHeight, declaredWidth, dropEmptyPages, pageAt, scrollToPage } from './docxPages'
import { sanitizeRendered } from './sanitizeRendered'
import { fixUndrawableImages } from './undrawableImages'

// docx-preview behind the DOCX display (specs/07-reader.md, "DOCX").

const OPTIONS = { inWrapper: false, breakPages: true, ignoreLastRenderedPageBreak: false, renderComments: false }

/** Space around the pages, in px; the display styles the host with it (p-3). */
export const DOCX_GUTTER = 12

/** The gutter around pages: none where a page fills the stage. */
const gutter = () => (fillsStage() ? 0 : DOCX_GUTTER)

/** A point of a page, as a fraction of it. */
type Point = { page: number; into: number }

type View = { container: HTMLDivElement; host: HTMLElement; pages: HTMLElement[]; zoom: number; wholePage: boolean; current: number; point: Point; placed: number | null; held: number | null; stage: string }

async function renderPages(host: HTMLElement, bytes: ArrayBuffer): Promise<HTMLElement[]> {
  await renderAsync(bytes, host, host, OPTIONS)
  sanitizeRendered(host)
  const pages = dropEmptyPages(host)
  await fixUndrawableImages(host)
  return pages
}

const declaredSize = (page: HTMLElement) => ({ width: declaredWidth(page), height: declaredHeight(page) })
const stageSize = (container: HTMLElement) => ({ width: container.clientWidth, height: container.clientHeight })

// The size the pages were last fitted to.
const sizeNow = (container: HTMLElement) => `${container.clientWidth}x${container.clientHeight}`

// The page the reader is on: the one gone to, until they scroll from where it
// left them (a short page may not reach the line pageAt looks at).
const pageNow = (view: View) => (view.container.scrollTop === view.held ? view.current : pageAt(view.container, view.pages))

// Where the top of the stage is: its page and how far into it.
function notePoint(view: View) {
  const index = pageNow(view)
  const page = view.pages[index]
  if (!page) return
  const { top, height } = page.getBoundingClientRect()
  view.point = { page: index, into: height ? (view.container.getBoundingClientRect().top - top) / height : 0 }
}

// The point read back at the top of the stage.
function scrollToPoint(view: View) {
  const page = view.pages[view.point.page]
  const { top, height } = page.getBoundingClientRect()
  // In one step: a scroll clamped halfway would be kept.
  view.container.scrollTop += top - view.container.getBoundingClientRect().top + view.point.into * height
}

// A page gone to is wanted at the top, even where the end of the document
// stopped short of it; else the point read, both of the last scroll heard of.
function scrollBack(view: View) {
  if (view.held === null) return scrollToPoint(view)
  scrollToPage(view.container, view.pages[view.current], gutter())
  view.held = view.container.scrollTop
}

// 100% is the page filling the stage width, or the whole declared page in
// the stage in fullscreen; the reader stays where they were.
function applyZoom(view: View) {
  const [first] = view.pages
  if (!first) return
  const fit = baseScale(declaredSize(first), stageSize(view.container), gutter(), view.wholePage)
  view.host.style.zoom = String((fit * view.zoom) / 100)
  fitStageEnd(view.container) // or the scroll stops short of the last page
  view.stage = sizeNow(view.container)
  scrollBack(view)
  view.placed = view.container.scrollTop
}

// Entering or leaving fullscreen puts the page the reader is on at the top, as
// one gone to, so the window's own resize that follows keeps it there. The
// stage changed before this and may have clamped the scroll: the page is the
// one seen before.
function showWholePage(view: View, wholePage: boolean) {
  view.wholePage = wholePage
  if (view.pages.length) view.held = view.container.scrollTop
  applyZoom(view)
}

function goTo(view: View, index: number) {
  const page = view.pages[Math.min(Math.max(index, 0), view.pages.length - 1)]
  if (page) scrollToPage(view.container, page, gutter())
}

// Goes to a page the person asked for, which is then the one reported.
function holdPage(view: View, index: number, events: PagedEvents) {
  if (!view.pages.length) return
  goTo(view, index)
  view.held = view.container.scrollTop
  view.current = Math.min(Math.max(index, 0), view.pages.length - 1)
  events.onPages({ current: view.current + 1, total: view.pages.length })
}

function turnPage(view: View, move: PageMove, events: PagedEvents) {
  const current = pageNow(view)
  const targets = { next: current + 1, previous: current - 1, first: 0, last: view.pages.length - 1 }
  holdPage(view, targets[move], events)
}

// Follows the person's scroll at once, ahead of any resize. A scroll of a
// stage that changed size is the browser clamping it: the new fit comes next.
function trackPage(view: View) {
  if (sizeNow(view.container) !== view.stage) return
  view.current = pageNow(view)
  if (view.container.scrollTop !== view.held) view.held = null
  // Not the scroll of a fit: cut short by the end, it would lose the point.
  if (view.container.scrollTop === view.placed) return
  // Gone elsewhere: coming back to where a fit left them is a scroll like any other.
  view.placed = null
  notePoint(view)
}

function reportPages(view: View, events: PagedEvents) {
  events.onPages({ current: view.current + 1, total: view.pages.length })
}

function watchScroll(view: View, events: PagedEvents) {
  let frame = 0
  const onScroll = () => {
    trackPage(view)
    cancelAnimationFrame(frame)
    frame = requestAnimationFrame(() => reportPages(view, events))
  }
  view.container.addEventListener('scroll', onScroll, { passive: true })
  return () => {
    cancelAnimationFrame(frame)
    view.container.removeEventListener('scroll', onScroll)
  }
}

// '#bookmark' (table of contents, cross references) scrolls to the bookmark
// in the document; any other link goes to the core, never to the webview.
function interceptLinks(view: View, onLink: (href: string) => void) {
  const onClick = (event: MouseEvent) => {
    const link = event.target instanceof Element ? event.target.closest('a') : null
    if (!link) return
    event.preventDefault()
    const href = link.getAttribute('href') ?? ''
    if (href.startsWith('#')) view.host.querySelector(`[id="${CSS.escape(href.slice(1))}"]`)?.scrollIntoView({ block: 'start' })
    else if (href) onLink(href)
  }
  view.container.addEventListener('click', onClick, true)
  return () => view.container.removeEventListener('click', onClick, true)
}

// A saved page is held like one gone to: a short one would move on at every
// opening.
function openOn(view: View, page: PageStart, events: PagedEvents) {
  const saved = resolvePageStart(page, view.pages.length)
  if (saved !== null) return holdPage(view, saved - 1, events)
  goTo(view, 0)
  view.current = pageAt(view.container, view.pages)
  notePoint(view)
  reportPages(view, events)
}

// Shows the rendered pages: zoom, saved page, then the watchers. A new stage
// size may have clamped the scroll: the fit keeps the page seen before.
function show(view: View, page: PageStart, events: PagedEvents) {
  applyZoom(view)
  openOn(view, page, events)
  return [watchScroll(view, events), interceptLinks(view, events.onLink), watchSize(view.container, () => applyZoom(view))]
}

function closeSession(session: { closed: boolean; stops: (() => void)[] }, host: HTMLElement) {
  session.closed = true
  session.stops.forEach((stop) => stop())
  revokeBlobUrls(host)
  host.remove()
}

// Before the room of the floating buttons, which stays last.
const addHost = (container: HTMLElement) => container.insertBefore(document.createElement('div'), container.querySelector(':scope > [data-stage-end]'))

// Each session renders into its own host, so a closed one that is still
// rendering never mixes its pages with the next one's.
export const openDocx: OpenPaged = (container, bytes, start, events) => {
  const host = addHost(container)
  const view: View = { container, host, pages: [], zoom: start.zoom, wholePage: false, current: 0, point: { page: 0, into: 0 }, placed: null, held: null, stage: '' }
  const session = { closed: false, stops: [] as (() => void)[] }
  renderPages(host, bytes).then((pages) => {
    // Closed while rendering: the URLs created since the close are freed here.
    if (session.closed) return revokeBlobUrls(host)
    view.pages = pages
    session.stops = show(view, start.page, events)
  }, events.onFailed)
  const setZoom = (zoom: number) => {
    view.zoom = zoom
    applyZoom(view)
  }
  return { turn: (move) => turnPage(view, move, events), goTo: (page) => holdPage(view, page - 1, events), setZoom, setWholePage: (wholePage) => showWholePage(view, wholePage), close: () => closeSession(session, host) }
}
