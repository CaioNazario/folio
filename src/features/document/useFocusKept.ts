import { type RefObject, useLayoutEffect, useState } from 'react'

const lost = () => document.activeElement === document.body || document.activeElement?.closest('[inert]') !== null

// The stage takes the focus only to not leave it nowhere. A press gives it up:
// the webview scrolls with the keys from the focused element, and the document
// scrolls in one inside the stage.
function holdFocus(stage: HTMLElement) {
  const release = () => stage.removeAttribute('tabindex')
  stage.tabIndex = -1
  stage.focus({ preventScroll: true })
  // Not on blur: the drawer and another window give the focus back to it.
  stage.addEventListener('pointerdown', release, { once: true })
}

// Two frames: a menu that closed with the toggle gives the focus back to its
// button in a task of its own, and that button may be out of reach by then.
function afterMenus(callback: () => void) {
  let frame = requestAnimationFrame(() => (frame = requestAnimationFrame(callback)))
  return () => cancelAnimationFrame(frame)
}

// Whether something had the focus when fullscreen last changed: read while
// rendering, before the controls leave.
function useHeldFocus(fullscreen: boolean) {
  const [seen, setSeen] = useState({ fullscreen, held: false, changed: false })
  if (seen.fullscreen !== fullscreen) setSeen({ fullscreen, held: document.activeElement !== document.body, changed: true })
  return seen
}

// Entering or leaving fullscreen, by whatever way, does not leave the focus
// nowhere (Design/specs/14-fullscreen.md, "Entrar e sair"): it goes to the
// document.
export function useFocusKept(fullscreen: boolean, stageRef: RefObject<HTMLElement | null>) {
  const seen = useHeldFocus(fullscreen)
  useLayoutEffect(() => {
    if (!seen.changed || !seen.held) return
    return afterMenus(() => stageRef.current && lost() && holdFocus(stageRef.current))
  }, [seen, stageRef])
}
