import { type RefObject, useCallback, useEffect, useRef, useState } from 'react'
import type { Drawer } from '@/components/ui/drawer-context'
import { dialogOpen, menuOpen } from '@/lib/overlays'
import { isAndroid } from '@/lib/platform'

const inTextField = (target: EventTarget | null) =>
  target instanceof Element && target.closest('input, textarea, [contenteditable]:not([contenteditable="false"])') !== null

/** Up to this width the desktop window is narrow (Design/specs/02-layout.md). */
const NARROW_QUERY = '(max-width: 860px)'

// Android has its drawer (12-android.md), and no narrow window.
function narrowQuery() {
  if (isAndroid() || typeof window.matchMedia !== 'function') return null
  return window.matchMedia(NARROW_QUERY)
}

// A narrow window starts collapsed; crossing the width either way collapses or
// shows the sidebar, and the user can still toggle it in between.
function useNarrowWindow(setOpen: (open: boolean) => void) {
  const [narrow, setNarrow] = useState(() => narrowQuery()?.matches ?? false)
  useEffect(() => {
    const query = narrowQuery()
    if (!query) return
    const apply = () => {
      setNarrow(query.matches)
      setOpen(!query.matches)
    }
    apply()
    query.addEventListener('change', apply)
    return () => query.removeEventListener('change', apply)
  }, [setOpen])
  return narrow
}

const isToggleKey = (event: KeyboardEvent) =>
  event.ctrlKey && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'b' && !inTextField(event.target)

// A dialog or a menu keeps the keyboard: the sidebar would open behind it.
const overlayOpen = () => dialogOpen() || menuOpen()

// In a narrow window, choosing a document or a view closes the sidebar over it.
function useCloseOnVisit(visit: number, close: () => void) {
  useEffect(() => {
    if (narrowQuery()?.matches) close()
  }, [visit, close])
}

// The buttons toggle through `press`, so that the focus follows them.
function usePress(toggle: () => void) {
  const pressedRef = useRef(false)
  const press = useCallback(() => {
    pressedRef.current = true
    toggle()
  }, [toggle])
  return { press, pressedRef }
}

// Collapsing the sidebar (Design/specs/02-layout.md, "Recolher a sidebar"):
// not remembered, so every start shows it; Ctrl+B toggles it. In fullscreen the
// sidebar is the drawer, and Ctrl+B opens and closes that instead
// (Design/specs/14-fullscreen.md, "Atalhos"); the collapse is kept for the way out.
export type SidebarToggle = {
  open: boolean
  narrow: boolean
  /** Open over the content of a narrow window. */
  overlay: boolean
  press: () => void
  pressedRef: RefObject<boolean>
  toggle: () => void
  show: () => void
  close: () => void
}

export function useSidebarToggle(fullscreen: boolean, drawer: Drawer, visit = 0): SidebarToggle {
  const [open, setOpen] = useState(() => !narrowQuery()?.matches)
  const toggle = useCallback(() => setOpen((value) => !value), [])
  const narrow = useNarrowWindow(setOpen)
  const toggleDrawer = drawer.open ? drawer.close : drawer.show
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!isToggleKey(event) || overlayOpen()) return
      event.preventDefault()
      if (fullscreen) toggleDrawer()
      else toggle()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [fullscreen, toggle, toggleDrawer])
  const show = useCallback(() => setOpen(true), [])
  const close = useCallback(() => setOpen(false), [])
  useCloseOnVisit(visit, close)
  return { open, narrow, overlay: open && narrow && !fullscreen, ...usePress(toggle), toggle, show, close }
}
