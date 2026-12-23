import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { TextWidth } from '@/lib/bindings/TextWidth'

/** The text column of a paginated chapter, in CSS pixels (Design/specs/17-epub.md, "Paginação"). */
export type Geometry = { width: number; height: number; gap: number }
export type Size = { width: number; height: number }

export const GAP = 40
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

function columnWidth(frame: Size, reading: EpubReading, zoom: number): number {
  const width = reading.style === 'custom' ? reading.text_width : 'medium'
  const sidePadding = Math.max(MIN_SIDE_PADDING, frame.width * SIDE_PADDING_RATIO)
  return Math.min(TEXT_WIDTH_EM[width] * fontPx(reading, zoom), frame.width - 2 * sidePadding)
}

export function geometryOf(frame: Size, reading: EpubReading, zoom: number): Geometry {
  const width = Math.max(1, Math.floor(columnWidth(frame, reading, zoom)))
  return { width, height: Math.max(1, Math.floor(frame.height - 2 * VERTICAL_PADDING)), gap: GAP }
}

export const pageCount = (scrollWidth: number, { width, gap }: Geometry) => Math.max(1, Math.round((scrollWidth + gap) / (width + gap)))

export const pageOffset = (page: number, { width, gap }: Geometry) => page * (width + gap)

const clamp = (page: number, pages: number) => Math.min(pages - 1, Math.max(0, page))

// The page that contains `fraction` of the chapter; the fraction is the start of the page.
export const pageOfFraction = (fraction: number, pages: number) => clamp(Math.floor(fraction * pages + 1e-6), pages)

export const pageOfLeft = (left: number, pages: number, { width, gap }: Geometry) => clamp(Math.floor(left / (width + gap)), pages)
