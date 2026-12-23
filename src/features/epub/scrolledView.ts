import { findAnchor, offsetRect } from './pagedView'

const range = (scroller: HTMLElement) => Math.max(0, scroller.scrollHeight - scroller.clientHeight)

export function scrollFraction(scroller: HTMLElement): number {
  const total = range(scroller)
  return total === 0 ? 0 : Math.min(1, Math.max(0, scroller.scrollTop / total))
}

export function scrollToFraction(scroller: HTMLElement, fraction: number) {
  scroller.scrollTop = fraction * range(scroller)
}

export function scrollToOffset(scroller: HTMLElement, content: HTMLElement, offset: number) {
  const rect = offsetRect(content, offset)
  if (rect) scroller.scrollTop += rect.top - scroller.getBoundingClientRect().top
}

export function scrollToAnchor(scroller: HTMLElement, content: HTMLElement, id: string) {
  const element = findAnchor(content, id)
  if (!element) return
  scroller.scrollTop += element.getBoundingClientRect().top - scroller.getBoundingClientRect().top
}

export const atBottom = (scroller: HTMLElement) => scroller.scrollTop >= range(scroller) - 1

// One screen down or up.
export function scrollScreen(scroller: HTMLElement, direction: 1 | -1) {
  scroller.scrollTop += direction * scroller.clientHeight
}
