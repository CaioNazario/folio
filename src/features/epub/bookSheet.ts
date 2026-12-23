import type { EpubReading } from '@/lib/bindings/EpubReading'
import { fontPx, type Geometry, type Size } from './geometry'

/** The class of the element that holds the chapter inside the shadow root. */
export const BOOK = '.folio-book'

export type SheetOptions = { geometry: Geometry; reading: EpubReading; zoom: number; dark: boolean; page: Size | null }

const LINE_HEIGHT = { compact: 1.35, normal: 1.6, relaxed: 1.9 }
const FONT_FAMILY = { book: null, serif: 'var(--font-serif)', sans: 'var(--font-sans)' }

// Images stay inside the page and are never split; a wide table scrolls by
// itself (specs/14-epub.md, S11). The height is in px: in % the image is split.
function mediaRules({ height }: Geometry): string {
  return `${BOOK} img, ${BOOK} svg { max-width: 100%; max-height: ${height}px; break-inside: avoid; }
${BOOK} table { display: block; max-width: 100%; overflow-x: auto; break-inside: avoid; }`
}

// Light: the book's own colors over the paper. Dark: the theme's colors win
// over the book's, images and SVGs stay as they are (Design/specs/17-epub.md, "Cores").
function colorRules(dark: boolean): string {
  if (!dark) return `${BOOK} { color: var(--paper-tx); }`
  return `${BOOK} { color: var(--tx-2) !important; }
${BOOK} *:not(img):not(svg) { color: var(--tx-2) !important; background: transparent !important; border-color: var(--line-6) !important; }
${BOOK} a, ${BOOK} a * { color: var(--accent) !important; }`
}

// "Personalizar leitura": family and line height on all the text, and the
// Folio's own paragraph spacing instead of the book's.
function customRules({ style, font_family, line_height }: EpubReading): string {
  if (style !== 'custom') return ''
  const justify = `${BOOK} p, ${BOOK} li { text-align: justify !important; hyphens: auto; -webkit-hyphens: auto; }`
  const family = FONT_FAMILY[font_family]
  const familyRule = family ? ` font-family: ${family} !important;` : ''
  return `${BOOK}, ${BOOK} * { line-height: ${LINE_HEIGHT[line_height]} !important;${familyRule} }
${BOOK} p { margin: 0 0 0.8em 0 !important; text-indent: 0 !important; }
${justify}`
}

function baseRules({ geometry, reading, zoom }: SheetOptions): string {
  const { width, height, gap } = geometry
  const paged = reading.flow === 'paginated'
  const columns = paged ? ` height: ${height}px; column-width: ${width}px; column-gap: ${gap}px; column-fill: auto;` : ' padding: 24px 0;'
  return `${BOOK} { box-sizing: border-box; width: ${width}px; margin: 0 auto; font-size: ${fontPx(reading, zoom)}px;${columns} }`
}

// A fixed-layout page is drawn at the size the book declares; the stage scales it.
function fixedRules({ width, height }: Size): string {
  return `${BOOK} { box-sizing: border-box; width: ${width}px; height: ${height}px; overflow: hidden; position: relative; }`
}

// The Folio's sheet, injected after the book's CSS so it wins ties.
export function bookSheet(options: SheetOptions): string {
  const { geometry, reading, dark, page } = options
  if (page) return fixedRules(page)
  return [baseRules(options), mediaRules(geometry), colorRules(dark), customRules(reading)].filter(Boolean).join('\n')
}
