// The width of a title on a template, always in Literata 700, whatever the
// reading font: the template is a drawing.

/** `--font-default-serif` (styles.css); the canvas takes no `var()`. */
const FAMILY = "'Literata Variable'"
const STACK = `${FAMILY}, Georgia, serif`
/** The width of a character, in sizes of the font, when there is no canvas. */
const CHAR_WIDTH = 0.53

let context: CanvasRenderingContext2D | null | undefined

function canvas(): CanvasRenderingContext2D | null {
  // jsdom has no canvas, and complains when asked for a context.
  if (typeof CanvasRenderingContext2D === 'undefined') return null
  context ??= document.createElement('canvas').getContext('2d')
  return context
}

export function titleWidth(text: string, size: number): number {
  const drawing = canvas()
  if (!drawing) return text.length * size * CHAR_WIDTH
  drawing.font = `700 ${size}px ${STACK}`
  return drawing.measureText(text).width
}

const requests = new Map<string, Promise<void>>()
const arrived = new Set<string>()

// The subsets of Literata load by character: each title asks for its own. A
// failure keeps the widths of the fallback font.
async function requestFont(title: string) {
  try {
    if (!document.fonts) return
    await document.fonts.load(`700 12px ${FAMILY}`, `${title}…`)
    arrived.add(title)
  } catch {
    // Nothing to tell: the title is already drawn.
  }
}

/** Asks once for the font of a title; resolves when it arrived or failed. */
export function loadTitleFont(title: string): Promise<void> {
  const request = requests.get(title) ?? requestFont(title)
  requests.set(title, request)
  return request
}

const withLiterata = (text: string, size: number) => titleWidth(text, size)

/** The measure of a title: another function once its font arrived, for who memoizes by it. */
export const measureFor = (title: string) => (arrived.has(title) ? withLiterata : titleWidth)
