import { type FocusEvent, useEffect, useRef } from 'react'

// A click here discards what was typed. Out of the document: the sidebar and
// "Voltar". Asked of the event's target, which in a book is the host of its
// shadow root: the <aside> notes of the book are no sidebar.
const OUT = 'aside, [data-leaves-document]'
// Going to the page would move these before their click lands: asked of the
// real element, which may be inside the book.
const MOVED = 'a[href], summary'

const within = (node: EventTarget | undefined | null, selector: string) => node instanceof Element && node.closest(selector) !== null

// Whether the field lost the focus to the person leaving: the window, or a
// click out of the document. The click is told by its pointer, since WebKit
// gives a clicked button no focus.
export function useLeavingBlur() {
  const leaving = useRef(false)
  useEffect(() => {
    const onPointerDown = (event: PointerEvent) => {
      leaving.current = within(event.target, OUT) || within(event.composedPath()[0], MOVED)
    }
    // A key pressed since then: whatever blurs the field now is not that click.
    const onKeyDown = () => (leaving.current = false)
    document.addEventListener('pointerdown', onPointerDown, true)
    document.addEventListener('keydown', onKeyDown, true)
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true)
      document.removeEventListener('keydown', onKeyDown, true)
    }
  }, [])
  // A window that loses the focus leaves the field as the active element.
  return (event: FocusEvent<HTMLInputElement>) => document.activeElement === event.target || leaving.current
}
