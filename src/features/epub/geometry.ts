import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { TextWidth } from '@/lib/bindings/TextWidth'

/** The text column of a paginated chapter, in CSS pixels (Design/specs/17-epub.md, "Paginação"). */
/** `width` is one column's; a page shows `columns` of them side by side. */
export type Geometry = { width: number; height: number; gap: number; columns: 1 | 2 }
export type Size = { width: number; height: number }

export const GAP = 40
const SPREAD_GAP = 64
/** From this width on, a paginated chapter shows two columns. */
const SPREAD_FROM = 1000
const BASE_FONT_PX = 16
const VERTICAL_PADDING = 24
const MIN_SIDE_PADDING = 16
const SIDE_PADDING_RATIO = 0.06
const TEXT_WIDTH_EM: Record<TextWidth, number> = { narrow: 30, medium: 38, wide: 48 }

// "Usar estilo do livro" keeps the book's size and the medium width.
export function fontPx(reading: EpubReading, zoom: number): number {
  const size = reading.style === 'custom' ? reading.font_size / 100 : 1
  return BASE_FONT_PX * size * (zoom / 100)
}

function columnWidth(frame: Size, reading: EpubReading, zoom: number, columns: 1 | 2): number {
  const width = reading.style === 'custom' ? reading.text_width : 'medium'
  const sidePadding = Math.max(MIN_SIDE_PADDING, frame.width * SIDE_PADDING_RATIO)
  const room = (frame.width - 2 * sidePadding - (columns - 1) * SPREAD_GAP) / columns
  return Math.min(TEXT_WIDTH_EM[width] * fontPx(reading, zoom), room)
}

export function geometryOf(frame: Size, reading: EpubReading, zoom: number): Geometry {
  const columns = reading.flow === 'paginated' && frame.width >= SPREAD_FROM ? 2 : 1
  const width = Math.max(1, Math.floor(columnWidth(frame, reading, zoom, columns)))
  const height = Math.max(1, Math.floor(frame.height - 2 * VERTICAL_PADDING))
  return { width, height, gap: columns === 2 ? SPREAD_GAP : GAP, columns }
}

/** The width of what one page shows. */
export const spreadWidth = ({ width, gap, columns }: Geometry) => columns * width + (columns - 1) * gap

// From the start of a page to the start of the next one.
const pageStride = (geometry: Geometry) => spreadWidth(geometry) + geometry.gap

export function pageCount(scrollWidth: number, geometry: Geometry): number {
  const used = Math.round((scrollWidth + geometry.gap) / (geometry.width + geometry.gap))
  return Math.max(1, Math.ceil(used / geometry.columns))
}

export const pageOffset = (page: number, geometry: Geometry) => page * pageStride(geometry)

const clamp = (page: number, pages: number) => Math.min(pages - 1, Math.max(0, page))

// The page that contains `fraction` of the chapter; the fraction is the start of the page.
export const pageOfFraction = (fraction: number, pages: number) => clamp(Math.floor(fraction * pages + 1e-6), pages)

export const pageOfLeft = (left: number, pages: number, geometry: Geometry) => clamp(Math.floor(left / pageStride(geometry)), pages)
