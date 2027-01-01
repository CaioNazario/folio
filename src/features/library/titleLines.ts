// The wrapping of the title drawn on a template (Design/specs/04-home.md,
// "Capa"): SVG text does not wrap by itself.

/** Far more than three lines hold; a longer title is not worth measuring. */
const MAX_CHARS = 300
const ELLIPSIS = '…'

type Fits = (text: string) => boolean

// A cut never splits an accent or a composed emoji from its letter.
const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' })
const graphemes = (text: string) => Array.from(segmenter.segment(text), (part) => part.segment)

// How many of `chars` fit on a line, found by halving: at least one.
function fitting(chars: string[], fits: Fits): number {
  let low = 1
  let high = chars.length
  while (low < high) {
    const middle = Math.ceil((low + high) / 2)
    if (fits(chars.slice(0, middle).join(''))) low = middle
    else high = middle - 1
  }
  return low
}

// Breaks at a space; a word longer than the line breaks where the line ends.
function firstLine(text: string, fits: Fits): string {
  if (fits(text)) return text
  const chars = graphemes(text)
  const line = chars.slice(0, fitting(chars, fits)).join('')
  if (text[line.length] === ' ') return line
  const space = line.lastIndexOf(' ')
  return space > 0 ? line.slice(0, space) : line
}

function lastLine(text: string, fits: Fits): string {
  if (fits(text)) return text
  const chars = graphemes(text)
  const count = fitting(chars, (start) => fits(start + ELLIPSIS))
  return chars.slice(0, count).join('').trimEnd() + ELLIPSIS
}

export function titleLines(title: string, fits: Fits, maxLines: number): string[] {
  let rest = graphemes(title.trim().replace(/\s+/g, ' ')).slice(0, MAX_CHARS).join('')
  const lines: string[] = []
  while (rest && lines.length < maxLines - 1) {
    const line = firstLine(rest, fits)
    lines.push(line)
    rest = rest.slice(line.length).trimStart()
  }
  return rest ? [...lines, lastLine(rest, fits)] : lines
}
