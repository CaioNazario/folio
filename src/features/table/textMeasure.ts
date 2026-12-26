// The width of a text in the grid's font at 100% (Design/specs/15-tabela.md,
// "Largura das colunas"). Each character is measured once per weight and the
// widths are added up: measuring every sampled cell on the canvas is too slow.

import { chosenInterfaceFont, subscribeFontChoices } from '@/features/preferences/fonts'

export type Measure = {
  (text: string, bold: boolean, size: number): number
  /** A digit at `BASE_SIZE`, neither rounded up nor bordered. Absent without a canvas. */
  digit?: number
}

/** The width of a character when there is no canvas to measure it. */
const CHAR_WIDTH = 7.2

/** The size the characters are measured at; other sizes are proportional. */
export const BASE_SIZE = 12
/** The grid is drawn in `--font-sans` (styles.css); the canvas takes no `var()`. */
const DEFAULT_STACK = 'Cantarell, system-ui, sans-serif'
const gridFont = () => [chosenInterfaceFont(), DEFAULT_STACK].filter(Boolean).join(', ')
/** The line on the right of a cell takes its own pixel. */
const BORDER = 1

const byLength: Measure = (text, _bold, size) => (text.length * CHAR_WIDTH * size) / BASE_SIZE

function canvasMeasure(context: CanvasRenderingContext2D, font: string): Measure {
  const caches = [new Map<string, number>(), new Map<string, number>()]
  const widthOf = (char: string, bold: boolean) => {
    const cache = caches[Number(bold)]
    const known = cache.get(char)
    if (known !== undefined) return known
    context.font = `${bold ? 700 : 400} ${BASE_SIZE}px ${font}`
    const { width } = context.measureText(char)
    cache.set(char, width)
    return width
  }
  const measure: Measure = (text, bold, size) => {
    let total = 0
    for (const char of text) total += widthOf(char, bold)
    return Math.ceil((total * size) / BASE_SIZE) + BORDER
  }
  measure.digit = widthOf('0', false)
  return measure
}

function createMeasure(font: string): Measure {
  // jsdom has no canvas, and complains when asked for a context.
  if (typeof CanvasRenderingContext2D === 'undefined') return byLength
  const context = document.createElement('canvas').getContext('2d')
  return context ? canvasMeasure(context, font) : byLength
}

let measure: Measure | undefined
let measuredFont = ''

export function gridMeasure(): Measure {
  const font = gridFont()
  if (measure && font === measuredFont) return measure
  measuredFont = font
  measure = createMeasure(font)
  return measure
}

// A subset of the font that arrives later replaces the fallback's widths: the
// measure is made anew, and its identity tells the grid to size the columns again.
document.fonts?.addEventListener('loadingdone', () => {
  measure = undefined
})

/**
 * Calls `change` when fonts finish loading or another one is chosen (a system
 * font loads nothing); `gridMeasure` is new by then.
 */
export function subscribeFontLoads(change: () => void) {
  const unsubscribe = subscribeFontChoices(change)
  document.fonts?.addEventListener('loadingdone', change)
  return () => {
    unsubscribe()
    document.fonts?.removeEventListener('loadingdone', change)
  }
}
