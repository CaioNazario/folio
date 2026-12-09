import { PDFJS_OPTIONS, pdfjs } from './pdfjs'
import 'pdfjs-dist/web/pdf_viewer.css'
import { EventBus, PDFLinkService, PDFViewer } from 'pdfjs-dist/web/pdf_viewer.mjs'
import type { PageMove } from '../pageScroll'
import { fillsStage } from '../paged/fill'
import type { OpenPaged, PagedEvents, PagedStart } from '../paged/types'
import { watchSize } from '../paged/watchSize'
import { type ContentBox, fitZoom } from '../zoom'
import { baseScaleValue } from './scaleValue'

// The pdf.js viewer behind the PDF display (specs/07-reader.md, "PDF").

type Viewer = { eventBus: EventBus; linkService: PDFLinkService; viewer: PDFViewer }

function createViewer(container: HTMLDivElement): Viewer {
  const eventBus = new EventBus()
  const linkService = new PDFLinkService({ eventBus })
  // Named explicitly: pdf.js would take the container's first child, which
  // may be an element it left there in an earlier session.
  const pages = container.querySelector<HTMLDivElement>('.pdfViewer') ?? undefined
  // Without borders, pdf.js fits 'page-width' to the whole stage width.
  const viewer = new PDFViewer({ container, viewer: pages, eventBus, linkService, removePageBorders: fillsStage() })
  linkService.setViewer(viewer)
  return { eventBus, linkService, viewer }
}

// 100% is the current page filling the stage width, or the whole page in
// the stage in fullscreen (Design/specs/14-fullscreen.md, "Página inteira").
function applyZoom(viewer: PDFViewer, zoom: number, wholePage: boolean) {
  if (viewer.pagesCount === 0) return
  viewer.currentScaleValue = baseScaleValue(wholePage)
  viewer.currentScale = (viewer.currentScale * zoom) / 100
}

const currentPage = (viewer: PDFViewer): HTMLElement | null => viewer.getPageView(viewer.currentPageNumber - 1)?.div ?? null

// Where the text of `page` sits, from the spans of its text layer; null
// before pdf.js drew that layer, or on a page without text.
function contentBox(page: HTMLElement): ContentBox | null {
  const frame = page.getBoundingClientRect()
  const rects = [...page.querySelectorAll('.textLayer span')].map((span) => span.getBoundingClientRect()).filter((rect) => rect.width > 0)
  if (rects.length === 0 || frame.width === 0) return null
  const left = Math.min(...rects.map((rect) => rect.left))
  const right = Math.max(...rects.map((rect) => rect.right))
  const top = Math.min(...rects.map((rect) => rect.top))
  return { left: (left - frame.left) / frame.width, right: (right - frame.left) / frame.width, top: (top - frame.top) / frame.height }
}

// Scrolls so the text of the current page is centred across the stage, its
// first line near the top.
function alignTo(container: HTMLElement, viewer: PDFViewer, box: ContentBox) {
  const page = currentPage(viewer)
  if (!page) return
  const frame = page.getBoundingClientRect()
  const origin = container.getBoundingClientRect()
  const text = (box.right - box.left) * frame.width
  container.scrollLeft += frame.left - origin.left + box.left * frame.width - (container.clientWidth - text) / 2
  container.scrollTop += frame.top - origin.top + box.top * frame.height - 16
}

// "Ajustar ao conteúdo": `measure` gives the zoom that fits the current
// page's text, and `align`, called after that zoom applies, scrolls to it.
function contentFitter(container: HTMLElement, viewer: PDFViewer, zoom: () => number) {
  let box: ContentBox | null = null
  const align = () => {
    const target = box
    box = null
    if (target) requestAnimationFrame(() => alignTo(container, viewer, target))
  }
  const measure = () => {
    const page = currentPage(viewer)
    box = page && contentBox(page)
    const fitted = box && fitZoom(zoom(), box)
    if (fitted === zoom()) align()
    return fitted
  }
  return { measure, align }
}

function turnPage(viewer: PDFViewer, move: PageMove) {
  if (move === 'next') viewer.nextPage()
  else if (move === 'previous') viewer.previousPage()
  else viewer.currentPageNumber = move === 'first' ? 1 : viewer.pagesCount
}

// Opens on the saved page, or on the last one if the PDF has fewer now.
function watchPages({ eventBus, viewer }: Viewer, start: PagedStart, applyNow: () => void, events: PagedEvents) {
  const report = () => events.onPages({ current: viewer.currentPageNumber, total: viewer.pagesCount })
  eventBus.on('pagesinit', () => {
    applyNow()
    if (start.page) viewer.currentPageNumber = Math.min(start.page, viewer.pagesCount)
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

// Emptying the viewer also removes the hidden element pdf.js puts in the
// container, so the next session there starts from a clean container.
function closeViewer({ viewer, linkService }: Viewer, task: { destroy: () => Promise<void> }, stops: (() => void)[]) {
  stops.forEach((stop) => stop())
  viewer.setDocument(null)
  linkService.setDocument(null)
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
  watchPages(parts, start, scale.apply, events)
  const task = loadDocument(bytes, parts, events)
  const stops = [interceptLinks(container, events.onLink), watchSize(container, scale.apply)]
  const fit = contentFitter(container, parts.viewer, scale.zoom)
  const setZoom = (value: number) => {
    scale.setZoom(value)
    fit.align()
  }
  const close = () => closeViewer(parts, task, stops)
  const { setWholePage } = scale
  return { turn: (move) => turnPage(parts.viewer, move), setZoom, setWholePage, fitContent: fit.measure, close }
}
