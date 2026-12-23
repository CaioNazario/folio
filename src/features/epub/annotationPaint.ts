import type { Annotation } from '@/lib/bindings/Annotation'
import type { AnnotationColor } from '@/lib/bindings/AnnotationColor'
import type { AnnotationStyle } from '@/lib/bindings/AnnotationStyle'
import { findPassage, textSegments } from './passage'

export const STYLES: AnnotationStyle[] = ['highlight', 'underline', 'squiggly', 'strikethrough']
export const COLORS: AnnotationColor[] = ['red', 'yellow', 'green', 'blue', 'purple']

const PREFIX = 'folio-mark'
const nameOf = ({ style, color }: Annotation) => `${PREFIX}-${style}-${color}`
const supportsHighlights = () => typeof Highlight !== 'undefined' && typeof CSS !== 'undefined' && 'highlights' in CSS

function declarations(style: AnnotationStyle, color: AnnotationColor): string {
  const ink = `var(--ann-${color})`
  if (style === 'highlight') return `background-color: color-mix(in srgb, ${ink} 42%, transparent) !important;`
  const line = { underline: 'underline solid 2px', squiggly: 'underline wavy 1.5px', strikethrough: 'line-through solid 2px' }[style]
  return `text-decoration: ${line} ${ink} !important;`
}

/** The look of every mark, for the sheet of the chapter's shadow root. */
export function markRules(): string {
  const highlights = supportsHighlights()
  return STYLES.flatMap((style) =>
    COLORS.map((color) => {
      const name = `${PREFIX}-${style}-${color}`
      const selector = highlights ? `::highlight(${name})` : `.folio-book span.${name}`
      return `${selector} { ${declarations(style, color)} }`
    }),
  ).join('\n')
}

function highlight(content: HTMLElement, annotations: Annotation[]): () => void {
  const groups = new Map<string, Range[]>()
  for (const annotation of annotations) {
    const range = findPassage(content, annotation)
    if (range) groups.set(nameOf(annotation), [...(groups.get(nameOf(annotation)) ?? []), range])
  }
  groups.forEach((ranges, name) => CSS.highlights.set(name, new Highlight(...ranges)))
  return () => groups.forEach((_, name) => CSS.highlights.delete(name))
}

// Older WebViews: each stretch of text goes inside an element of its own.
function wrap(content: HTMLElement, annotations: Annotation[]): () => void {
  const spans: HTMLElement[] = []
  for (const annotation of annotations) {
    const range = findPassage(content, annotation)
    for (const segment of range ? textSegments(range) : []) {
      const span = document.createElement('span')
      span.className = nameOf(annotation)
      segment.surroundContents(span)
      spans.push(span)
    }
  }
  return () => {
    spans.reverse().forEach((span) => span.replaceWith(...span.childNodes))
    content.normalize()
  }
}

/** Marks the annotations of one chapter on its page; returns how to take them off. */
export function paintAnnotations(content: HTMLElement, annotations: Annotation[]): () => void {
  return supportsHighlights() ? highlight(content, annotations) : wrap(content, annotations)
}

/** The annotation whose text is under a point of the screen. */
export function annotationAt(content: HTMLElement, annotations: Annotation[], x: number, y: number): { id: string; rect: DOMRect } | null {
  for (const annotation of annotations.toReversed()) {
    const range = findPassage(content, annotation)
    const rects = range ? textSegments(range).flatMap((segment) => [...segment.getClientRects()]) : []
    const rect = rects.find((box) => x >= box.left && x <= box.right && y >= box.top && y <= box.bottom)
    if (rect) return { id: annotation.id, rect }
  }
  return null
}
