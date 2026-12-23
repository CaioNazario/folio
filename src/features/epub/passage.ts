// Passages of a chapter, as character positions in the text of `.folio-book`
// (the contract of the annotation commands: code points, not UTF-16 units).

export type Passage = { start: number; end: number; quote: string }

const length = (text: string) => [...text].length

function textNodes(content: Node): Text[] {
  const walker = document.createTreeWalker(content, NodeFilter.SHOW_TEXT)
  const nodes: Text[] = []
  while (walker.nextNode()) nodes.push(walker.currentNode as Text)
  return nodes
}

// The text node and UTF-16 index of a position; null past the end of the text.
function pointAt(nodes: Text[], position: number, isEnd: boolean): [Text, number] | null {
  let before = 0
  for (const node of nodes) {
    const points = [...node.data]
    const next = before + points.length
    if (isEnd ? position <= next : position < next) return [node, points.slice(0, position - before).join('').length]
    before = next
  }
  return null
}

export function rangeAt(content: HTMLElement, start: number, end: number): Range | null {
  const nodes = textNodes(content)
  const from = pointAt(nodes, start, false)
  const to = pointAt(nodes, end, true)
  if (!from || !to) return null
  const range = document.createRange()
  range.setStart(...from)
  range.setEnd(...to)
  return range
}

/** The range of a kept passage, or null when the chapter no longer reads the same there. */
export function findPassage(content: HTMLElement, { start, end, quote }: Passage): Range | null {
  const range = rangeAt(content, start, end)
  return range?.toString() === quote ? range : null
}

/** One range per text node the passage crosses: no element boxes in between. */
export function textSegments(range: Range): Range[] {
  const root = range.commonAncestorContainer
  const nodes = root instanceof Text ? [root] : textNodes(root).filter((node) => range.intersectsNode(node))
  return nodes.flatMap((node) => {
    const segment = document.createRange()
    segment.setStart(node, node === range.startContainer ? range.startOffset : 0)
    segment.setEnd(node, node === range.endContainer ? range.endOffset : node.length)
    return segment.collapsed ? [] : [segment]
  })
}

// The passage a range of the chapter covers, without the blanks at its ends.
function passageOf(content: HTMLElement, range: Range): Passage | null {
  const before = document.createRange()
  before.selectNodeContents(content)
  before.setEnd(range.startContainer, range.startOffset)
  const text = range.toString()
  const quote = text.trim()
  if (!quote) return null
  const start = length(before.toString()) + length(text.slice(0, text.length - text.trimStart().length))
  return { start, end: start + length(quote), quote }
}

type ShadowSelection = ShadowRoot & { getSelection?: () => Selection | null }
type ComposedSelection = Selection & { getComposedRanges?: (options: { shadowRoots: ShadowRoot[] }) => StaticRange[] }

// A selection inside a shadow root is read differently per engine: Chromium
// has shadowRoot.getSelection, WebKit has getComposedRanges.
function selectedRange(root: ShadowRoot): Range | null {
  const own = (root as ShadowSelection).getSelection?.()
  const selection: ComposedSelection | null = own ?? window.getSelection()
  if (!selection || selection.rangeCount === 0) return null
  const composed = own ? undefined : selection.getComposedRanges?.({ shadowRoots: [root] })[0]
  if (!composed) return selection.getRangeAt(0)
  const range = document.createRange()
  range.setStart(composed.startContainer, composed.startOffset)
  range.setEnd(composed.endContainer, composed.endOffset)
  return range
}

/** What is selected in the chapter, and where on the screen the selection ends. */
export function readSelection(content: HTMLElement): { passage: Passage; rect: DOMRect } | null {
  const root = content.getRootNode()
  if (!(root instanceof ShadowRoot)) return null
  const range = selectedRange(root)
  if (!range || range.collapsed || !content.contains(range.startContainer) || !content.contains(range.endContainer)) return null
  const passage = passageOf(content, range)
  const rect = textSegments(range).flatMap((segment) => [...segment.getClientRects()]).at(-1)
  return passage && rect ? { passage, rect } : null
}
