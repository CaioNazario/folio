import { scrollRange, scrollTopFor } from '@/features/document/stageRoom'
import { fitStageEnd } from '@/features/document/useOverflows'
import { findAnchor } from './pagedView'

export function scrollToFraction(scroller: HTMLElement, fraction: number) {
  scroller.scrollTop = scrollTopFor(scroller, fraction)
}

export function scrollToAnchor(scroller: HTMLElement, content: HTMLElement, id: string) {
  const element = findAnchor(content, id)
  if (!element) return
  fitStageEnd(scroller)
  scroller.scrollTop += element.getBoundingClientRect().top - scroller.getBoundingClientRect().top
}

export const atBottom = (scroller: HTMLElement) => scroller.scrollTop >= scrollRange(scroller) - 1

// One screen down or up.
export function scrollScreen(scroller: HTMLElement, direction: 1 | -1) {
  scroller.scrollTop += direction * scroller.clientHeight
}
