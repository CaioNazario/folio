import { PDFJS_OPTIONS, pdfjs } from './pdfjs'
import 'pdfjs-dist/web/pdf_viewer.css'
import { EventBus, PDFLinkService, PDFViewer } from 'pdfjs-dist/web/pdf_viewer.mjs'
import type { PageMove } from '../pageScroll'
import { fitStageEnd } from '../useOverflows'
import { fillsStage } from '../paged/fill'
import { resolvePageStart } from '../paged/pageStart'
import type { OpenPaged, PagedEvents, PagedStart } from '../paged/types'
import { watchSize } from '../paged/watchSize'
import { baseScaleValue } from './scaleValue'

// The pdf.js viewer behind the PDF display (specs/07-reader.md, "PDF").

type Viewer = { eventBus: EventBus; linkService: PDFLinkService; viewer: PDFViewer; observing: AbortController }

function createViewer(container: HTMLDivElement): Viewer {
  const eventBus = new EventBus()
  const linkService = new PDFLinkService({ eventBus })
  // Named explicitly: pdf.js would take the container's first child, which
  // may be an element it left there in an earlier session.
  const pages = container.querySelector<HTMLDivElement>('.pdfViewer') ?? undefined
  // Without borders, pdf.js fits 'page-width' to the whole stage width.
  const observing = new AbortController()
  const layout = { container, viewer: pages, removePageBorders: fillsStage() }
  // A variable, not a literal: pdf.js reads `abortSignal`, but its types omit it.
  const options = { ...layout, eventBus, linkService, abortSignal: observing.signal }
  const viewer = new PDFViewer(options)
  linkService.setViewer(viewer)
  return { eventBus, linkService, viewer, observing }
}

// 100% is the current page filling the stage width, or the whole page in
// the stage in fullscreen (Design/specs/14-fullscreen.md, "Página inteira").
function applyZoom(viewer: PDFViewer, zoom: number, wholePage: boolean) {
  if (viewer.pagesCount === 0) return
  viewer.currentScaleValue = baseScaleValue(wholePage)
  viewer.currentScale = (viewer.currentScale * zoom) / 100
}

function turnPage(viewer: PDFViewer, move: PageMove) {
  if (move === 'next') viewer.nextPage()
  else if (move === 'previous') viewer.previousPage()
  else viewer.currentPageNumber = move === 'first' ? 1 : viewer.pagesCount
}

function goToPage(viewer: PDFViewer, page: number) {
  viewer.currentPageNumber = page
}

// Opens on the saved page, or on the last one if the PDF has fewer now.
function watchPages({ eventBus, viewer, container }: Viewer & { container: HTMLElement }, start: PagedStart, applyNow: () => void, events: PagedEvents) {
  const report = () => events.onPages({ current: viewer.currentPageNumber, total: viewer.pagesCount })
  eventBus.on('pagesinit', () => {
    applyNow()
    fitStageEnd(container) // or the scroll stops short of the last page
    const page = resolvePageStart(start.page, viewer.pagesCount)
    if (page) viewer.currentPageNumber = page
    report()
  })
  eventBus.on('pagechanging', report)
}

// pdf.js follows in-document destinations ('#...') itself; any other link
// goes to the core, never to the webview.
function interceptLinks(container: HTMLElement, onLink: (href: string) => void) {
  const onClick = (event: MouseEvent) => {
    const link = event.target instanceof Element ? event.target.closest('a') : null
    const href = link?.getAttribute('href')
    if (!href || href.startsWith('#')) return
    event.preventDefault()
    event.stopPropagation()
    onLink(href)
  }
  container.addEventListener('click', onClick, true)
  return () => container.removeEventListener('click', onClick, true)
}

function loadDocument(bytes: ArrayBuffer, { linkService, viewer }: Viewer, events: PagedEvents) {
  const task = pdfjs.getDocument({ data: new Uint8Array(bytes), ...PDFJS_OPTIONS })
  task.onPassword = (submit: (password: string) => void, reason: number) =>
    events.onPassword(reason === pdfjs.PasswordResponses.INCORRECT_PASSWORD, submit)
  task.promise.then((document) => {
    viewer.setDocument(document)
    linkService.setDocument(document)
  }, events.onFailed)
  return task
}

// pdf.js drops its page cache on close without destroying the pages, leaving
// their canvases at full size until the garbage collector runs.
function destroyPages(viewer: PDFViewer) {
  const pages: Set<{ destroy: () => void }> = viewer.getCachedPageViews()
  pages.forEach((page) => page.destroy())
}

// Emptying the viewer also removes the hidden element pdf.js puts in the
// container, so the next session there starts from a clean container.
function closeViewer(parts: Viewer, task: { destroy: () => Promise<void> }, stops: (() => void)[]) {
  stops.forEach((stop) => stop())
  destroyPages(parts.viewer)
  parts.viewer.setDocument(null)
  parts.linkService.setDocument(null)
  // Only after the text layers are gone: pdf.js ties its shared text
  // selection listener to this signal, and re-adds it for the next document
  // only once no old text layer is registered.
  parts.observing.abort()
  void task.destroy()
}

// The zoom and the base of 100%, applied to the viewer whenever either changes.
function scaleState(viewer: PDFViewer, initial: number) {
  let zoom = initial
  let wholePage = false
  const apply = () => applyZoom(viewer, zoom, wholePage)
  const setZoom = (value: number) => {
    zoom = value
    apply()
  }
  const setWholePage = (value: boolean) => {
    wholePage = value
    apply()
  }
  return { apply, setZoom, setWholePage, zoom: () => zoom }
}

// Shows `bytes` in `container`, which must be absolutely positioned and hold
// an empty `.pdfViewer` div. pdf.js takes the buffer: pass a copy to keep it.
export const openPdf: OpenPaged = (container, bytes, start, events) => {
  const parts = createViewer(container)
  const scale = scaleState(parts.viewer, start.zoom)
  watchPages({ ...parts, container }, start, scale.apply, events)
  const task = loadDocument(bytes, parts, events)
  const stops = [interceptLinks(container, events.onLink), watchSize(container, scale.apply)]
  const close = () => closeViewer(parts, task, stops)
  const { setWholePage } = scale
  return { turn: (move) => turnPage(parts.viewer, move), goTo: (page) => goToPage(parts.viewer, page), setZoom: scale.setZoom, setWholePage, close }
}
