import type { PageMove } from '../pageScroll'

// What a paged display (PDF, DOCX) and its engine say to each other
// (specs/07-reader.md, "Exibição"). The display only talks to the engine
// through these, so tests can replace the engine.

export type Pages = { current: number; total: number }

export type PagedEvents = {
  /** The engine needs a password (pdf.js); `wrong` after one was rejected. */
  onPassword: (wrong: boolean, submit: (password: string) => void) => void
  onPages: (pages: Pages) => void
  onFailed: (error: unknown) => void
  /** A link that does not point inside the document. */
  onLink: (href: string) => void
}

export type PagedStart = { page: number | null; zoom: number }

export type PagedSession = {
  turn: (move: PageMove) => void
  setZoom: (zoom: number) => void
  /** 100% becomes the whole page in the stage (fullscreen), not the width. */
  setWholePage: (wholePage: boolean) => void
  /** The zoom at which the current page's text fills the stage width, then
   * scrolled to; null when the engine cannot tell. */
  fitContent: () => number | null
  close: () => void
}

/** Measures the zoom of "Ajustar ao conteúdo" on the document on the stage. */
export type Fitter = () => number | null

/** Shows `bytes` in `container`; the engine may take the buffer. */
export type OpenPaged = (container: HTMLDivElement, bytes: ArrayBuffer, start: PagedStart, events: PagedEvents) => PagedSession

/** Turns the pages of the document on the stage (the page keys). */
export type Pager = (move: PageMove) => void
