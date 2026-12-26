import { useEffect } from 'react'
import { VIEW_BUTTON } from '@/components/ui/sidebar-focus'
import type { PageMove } from '@/features/document/pageScroll'
import { sidebarOver } from '@/lib/overlays'

// Space on a control activates it; only a space on the page turns it. The
// sidebar's buttons keep the focus of the click that opened the book: they do not
// count, nor does the header's button that gets it back when the sidebar leaves.
const OWN_SPACE = 'input, textarea, select, [role="menu"], [role="menuitem"], [role="radio"], [contenteditable="true"]'

const SIDEBAR_CONTROL = `aside *, [data-sidebar-button="${VIEW_BUTTON['data-sidebar-button']}"]`

function onControl(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false
  const control = target.closest('button, a')
  return target.closest(OWN_SPACE) !== null || (control !== null && !control.matches(SIDEBAR_CONTROL))
}

// A summary of the book is behind its shadow root, where the event's target
// is the host: the composed path keeps the real element.
function onSummary(event: KeyboardEvent): boolean {
  const origin = event.composedPath()[0]
  return origin instanceof Element && origin.closest('summary') !== null
}

function spaceMove(event: KeyboardEvent): PageMove | null {
  if (event.key !== ' ' || event.ctrlKey || event.altKey || event.metaKey || event.defaultPrevented) return null
  if (sidebarOver() || onControl(event.target) || onSummary(event)) return null
  return event.shiftKey ? 'previous' : 'next'
}

// Space turns to the next page and Shift Space to the previous one
// (Design/specs/17-epub.md, "Atalhos"): the other formats do not use it.
export function useSpaceKeys(turn: (move: PageMove) => void) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const move = spaceMove(event)
      if (!move) return
      event.preventDefault()
      turn(move)
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [turn])
}
