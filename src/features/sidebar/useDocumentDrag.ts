import { type PointerEvent as ReactPointerEvent, type RefObject, useCallback, useEffect, useRef, useState } from 'react'
import { folderUnder, outsideWindow, swallowClickOnRelease, swallowNextClick } from './dragTargets'
import type { DocumentRef, FolderRef } from './types'
import { useEdgeScroll, useSpringOpen } from './useDragHelpers'

export type DragHandlers = {
  onMove: (document: DocumentRef, folder: FolderRef) => void
  onDragOut: (document: DocumentRef) => void
  onHoverOpen: (folder: FolderRef) => void
}

/** What the sidebar shows while a document is dragged: it changes only when
 * the drag starts or reaches another folder. The label follows the cursor
 * without rendering (`place`), so a long tree does not slow it down. */
export type DragView = { document: DocumentRef; x: number; y: number; target: FolderRef | null }

/** Where the label goes for the cursor at (x, y): beside it, on whole pixels.
 * Wayland gives fractional positions, and a label off the pixel grid blurs. */
export const ghostPosition = (x: number, y: number) => ({ left: `${Math.round(x) + 14}px`, top: `${Math.round(y) + 10}px` })

/** How far the pointer goes, pressed, before a click becomes a drag. */
const THRESHOLD_PX = 4

type Tools = {
  spring: ReturnType<typeof useSpringOpen>
  scroll: ReturnType<typeof useEdgeScroll>
  show: (view: DragView | null) => void
  place: (x: number, y: number) => void
  handlers: RefObject<DragHandlers>
}

type Press = {
  x: number
  y: number
  document: DocumentRef
  active: boolean
  /** The folder last shown as the target; undefined before the drag starts. */
  shown?: string | null
  tools: Tools
  end: (then?: () => void) => void
}

// Renders only when the target changes; otherwise just moves the label.
function track(press: Press, x: number, y: number, target: FolderRef | null) {
  const key = target ? JSON.stringify(target.path) : null
  press.tools.place(x, y)
  if (press.shown === key) return
  press.shown = key
  press.tools.show({ document: press.document, x, y, target })
}

function onMove(press: Press, event: PointerEvent) {
  press.active ||= Math.hypot(event.clientX - press.x, event.clientY - press.y) >= THRESHOLD_PX
  if (!press.active) return
  if (outsideWindow(event.clientX, event.clientY)) return press.end(() => press.tools.handlers.current.onDragOut(press.document))
  const target = folderUnder(event.clientX, event.clientY)
  press.tools.spring.hover(target)
  press.tools.scroll.follow(event.clientY)
  track(press, event.clientX, event.clientY, target)
}

// The Esc that stops a drag does nothing else, so the keys are heard first.
function onKey(press: Press, event: KeyboardEvent) {
  if (event.key !== 'Escape') return
  const dragging = press.active
  press.end()
  if (!dragging) return
  event.preventDefault()
  event.stopPropagation()
  swallowClickOnRelease()
}

function onUp(press: Press, event: PointerEvent) {
  const target = press.active ? folderUnder(event.clientX, event.clientY) : null
  press.end(() => {
    if (target) press.tools.handlers.current.onMove(press.document, target)
  })
}

function finish(press: Press) {
  press.tools.spring.cancel()
  press.tools.scroll.stop()
  press.tools.show(null)
  if (press.active) swallowNextClick()
}

// Follows one press on a document row until it ends: a short press stays a
// click; a drag moves the document to the folder it is dropped on, becomes
// the system drag when it leaves the window, or stops on Esc.
function follow(start: { x: number; y: number }, document: DocumentRef, tools: Tools) {
  const listeners: Record<string, (event: Event) => void> = {
    pointermove: (event) => onMove(press, event as PointerEvent),
    pointerup: (event) => onUp(press, event as PointerEvent),
    keydown: (event) => onKey(press, event as KeyboardEvent),
    mouseout: (event) => press.active && !(event as MouseEvent).relatedTarget && press.end(() => tools.handlers.current.onDragOut(document)),
  }
  const detach = () => Object.entries(listeners).forEach(([type, listener]) => window.removeEventListener(type, listener, type === 'keydown'))
  const press: Press = { ...start, document, active: false, tools, end: (then) => (detach(), finish(press), then?.()) }
  Object.entries(listeners).forEach(([type, listener]) => window.addEventListener(type, listener, type === 'keydown'))
}

// Dragging documents of the sidebar (specs/10-compartilhamento.md, "Arrastar
// para mover" and "Arrastar para fora"). The page follows the drag while it
// is inside the window, so Esc, the wheel and the list's own scrolling work.
export function useDocumentDrag(handlers: DragHandlers, area: RefObject<HTMLElement | null>) {
  const [view, setView] = useState<DragView | null>(null)
  const ghost = useRef<HTMLDivElement>(null)
  const place = useCallback((x: number, y: number) => ghost.current && Object.assign(ghost.current.style, ghostPosition(x, y)), [])
  const latest = useRef(handlers)
  useEffect(() => {
    latest.current = handlers
  })
  const spring = useSpringOpen(useCallback((folder: FolderRef) => latest.current.onHoverOpen(folder), []))
  const scroll = useEdgeScroll(area)
  const start = useCallback(
    (event: ReactPointerEvent, document: DocumentRef) => {
      if (event.button === 0) follow({ x: event.clientX, y: event.clientY }, document, { spring, scroll, show: setView, place, handlers: latest })
    },
    [spring, scroll, place],
  )
  return { start, view, ghost }
}
