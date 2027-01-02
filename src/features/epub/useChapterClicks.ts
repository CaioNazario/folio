import { type MouseEvent, useRef } from 'react'
import type { EpubNavigation } from './useEpubNavigation'

const EDGE = 1 / 3

// The link under a click, which may be inside the shadow root: the event is
// retargeted to its host there, the composed path keeps the real element.
function linkOf(event: MouseEvent): Element | null {
  const origin = event.nativeEvent.composedPath()[0]
  return origin instanceof Element ? origin.closest('a[href]') : null
}

// A <summary> opens its own text: a click there is not a page turn.
function onSummary(event: MouseEvent): boolean {
  const origin = event.nativeEvent.composedPath()[0]
  return origin instanceof Element && origin.closest('summary') !== null
}

function edgeMove(event: MouseEvent<HTMLElement>): 'next' | 'previous' | null {
  const { left, width } = event.currentTarget.getBoundingClientRect()
  const ratio = (event.clientX - left) / width
  if (ratio >= 1 - EDGE) return 'next'
  return ratio <= EDGE ? 'previous' : null
}

// A click that takes the focus from a typed page only goes there or gives it up:
// turning too would pass it. Asked before the focus moves.
function useLeftTypedPage() {
  const left = useRef(false)
  const onPointerDownCapture = () => (left.current = document.activeElement?.matches('[data-typed-page]') === true)
  return { left, onPointerDownCapture }
}

// A link never navigates the webview; in pagination a click on the outer
// thirds of the page turns it (Design/specs/17-epub.md, "Atalhos").
export function useChapterClicks(navigation: EpubNavigation, paginated: boolean) {
  const { left, onPointerDownCapture } = useLeftTypedPage()
  const onClick = (event: MouseEvent<HTMLElement>) => {
    if (event.target instanceof Element && event.target.closest('button')) return
    const link = linkOf(event)
    if (link) {
      event.preventDefault()
      return navigation.onLink(link.getAttribute('href') ?? '')
    }
    if (left.current || onSummary(event)) return
    const dragged = window.getSelection()?.isCollapsed === false // a selection is not a turn
    const move = paginated && !dragged ? edgeMove(event) : null
    if (move) navigation.turn(move)
  }
  return { onClick, onPointerDownCapture }
}
