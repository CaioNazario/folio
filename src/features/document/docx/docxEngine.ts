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

type View = { container: HTMLDivElement; host: HTMLElement; pages: HTMLElement[]; zoom: number; wholePage: boolean; current: number }

async function renderPages(host: HTMLElement, bytes: ArrayBuffer): Promise<HTMLElement[]> {
  await renderAsync(bytes, host, host, OPTIONS)
  sanitizeRendered(host)
  const pages = dropEmptyPages(host)
  await fixUndrawableImages(host)
  return pages
}

const declaredSize = (page: HTMLElement) => ({ width: declaredWidth(page), height: declaredHeight(page) })
const stageSize = (container: HTMLElement) => ({ width: container.clientWidth, height: container.clientHeight })

// 100% is the page filling the stage width, or the whole declared page in
// the stage in fullscreen; the reader stays on its page.
function applyZoom(view: View, index = pageAt(view.container, view.pages)) {
  const [first] = view.pages
  if (!first) return
  const page = view.pages[index]
  const fit = baseScale(declaredSize(first), stageSize(view.container), gutter(), view.wholePage)
  view.host.style.zoom = String((fit * view.zoom) / 100)
  fitStageEnd(view.container) // or the scroll stops short of the last page
  scrollToPage(view.container, page, gutter())
}

// The stage changed before this and may have clamped the scroll: the reader
// stays on the page seen before.
function showWholePage(view: View, wholePage: boolean) {
  view.wholePage = wholePage
  applyZoom(view, view.current)
}

function goTo(view: View, index: number) {
  const page = view.pages[Math.min(Math.max(index, 0), view.pages.length - 1)]
  if (page) scrollToPage(view.container, page, gutter())
}

function turnPage(view: View, move: PageMove) {
  const current = pageAt(view.container, view.pages)
  const targets = { next: current + 1, previous: current - 1, first: 0, last: view.pages.length - 1 }
  goTo(view, targets[move])
}

function reportPages(view: View, events: PagedEvents) {
  view.current = pageAt(view.container, view.pages)
  events.onPages({ current: view.current + 1, total: view.pages.length })
}

function watchScroll(view: View, events: PagedEvents) {
  let frame = 0
  const onScroll = () => {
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

// Shows the rendered pages: zoom, saved page, then the watchers.
function show(view: View, page: PageStart, events: PagedEvents) {
  applyZoom(view)
  goTo(view, (resolvePageStart(page, view.pages.length) ?? 1) - 1)
  reportPages(view, events)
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
  const view: View = { container, host, pages: [], zoom: start.zoom, wholePage: false, current: 0 }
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
  return { turn: (move) => turnPage(view, move), setZoom, setWholePage: (wholePage) => showWholePage(view, wholePage), close: () => closeSession(session, host) }
}
