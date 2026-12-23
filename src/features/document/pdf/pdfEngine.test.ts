import { beforeEach, expect, test, vi } from 'vitest'
import { openPdf } from './pdfEngine'

// pdf.js does not run in jsdom: a fake viewer records, in order, what closing
// does to it.
const pdf = vi.hoisted(() => ({ calls: [] as string[], signal: undefined as AbortSignal | undefined }))

vi.mock('./pdfjs', () => ({
  PDFJS_OPTIONS: {},
  pdfjs: { getDocument: () => ({ promise: new Promise(() => {}), destroy: async () => {} }) },
}))

vi.mock('pdfjs-dist/web/pdf_viewer.mjs', () => {
  const page = (number: number) => ({ destroy: () => pdf.calls.push(`destroy page ${number}`) })
  class PDFViewer {
    pagesCount = 0
    private pages = new Set([page(1), page(2)])
    constructor({ abortSignal }: { abortSignal?: AbortSignal }) {
      pdf.signal = abortSignal
      abortSignal?.addEventListener('abort', () => pdf.calls.push('abort'))
    }
    getCachedPageViews = () => new Set(this.pages)
    setDocument = (document: unknown) => pdf.calls.push(`setDocument ${String(document)}`)
  }
  class EventBus {
    on() {}
  }
  class PDFLinkService {
    setViewer() {}
    setDocument() {}
  }
  return { EventBus, PDFLinkService, PDFViewer }
})

beforeEach(() => {
  pdf.calls.length = 0
  pdf.signal = undefined
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  )
})

function openAndClose() {
  const events = { onPassword: vi.fn(), onPages: vi.fn(), onFailed: vi.fn(), onLink: vi.fn() }
  openPdf(document.createElement('div'), new ArrayBuffer(0), { page: null, zoom: 100 }, events).close()
}

test('closing a pdf destroys every page the viewer still holds', () => {
  openAndClose()

  expect(pdf.calls.filter((call) => call.startsWith('destroy'))).toEqual(['destroy page 1', 'destroy page 2'])
})

test('closing a pdf destroys its pages before the viewer lets go of the document', () => {
  openAndClose()

  expect(pdf.calls.slice(0, 3)).toEqual(['destroy page 1', 'destroy page 2', 'setDocument null'])
})

test("closing a pdf stops the viewer's observers after its pages are gone", () => {
  openAndClose()

  expect(pdf.signal?.aborted).toBe(true)
  expect(pdf.calls).toEqual(['destroy page 1', 'destroy page 2', 'setDocument null', 'abort'])
})
