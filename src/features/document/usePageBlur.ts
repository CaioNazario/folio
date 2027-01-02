import { type FocusEvent, useEffect, useRef } from 'react'

// A click here discards what was typed: the sidebar and "Voltar" leave the
// document, and going to the page would move a link before its click lands.
const LEAVING = 'aside, a[href], [data-leaves-document]'

// Whether the field lost the focus to the person leaving: the window, or a
// click out of the document. The click is told by its pointer, since WebKit
// gives a clicked button no focus.
export function useLeavingBlur() {
  const leaving = useRef(false)
  useEffect(() => {
    const onPointerDown = (event: PointerEvent) => {
      leaving.current = event.target instanceof Element && event.target.closest(LEAVING) !== null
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
