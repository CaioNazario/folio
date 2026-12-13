import { useCallback, useEffect, useState } from 'react'
import type { Drawer } from '@/components/ui/drawer-context'

const inTextField = (target: EventTarget | null) =>
  target instanceof Element && target.closest('input, textarea, [contenteditable="true"]') !== null

/** Below this width the desktop sidebar collapses by itself (Design/specs/02-layout.md). */
const NARROW_BELOW = 720

// Crossing below the width collapses the sidebar and crossing back shows it
// again; the button and Ctrl+B still toggle it in between.
function useNarrowCollapse(setOpen: (open: boolean) => void) {
  useEffect(() => {
    if (typeof window.matchMedia !== 'function') return
    const narrow = window.matchMedia(`(max-width: ${NARROW_BELOW - 1}px)`)
    const apply = () => setOpen(!narrow.matches)
    apply()
    narrow.addEventListener('change', apply)
    return () => narrow.removeEventListener('change', apply)
  }, [setOpen])
}

const isToggleKey = (event: KeyboardEvent) =>
  event.ctrlKey && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'b' && !inTextField(event.target)

// Collapsing the sidebar (Design/specs/02-layout.md, "Recolher a sidebar"):
// not remembered, so every start shows it; Ctrl+B toggles it. In fullscreen the
// sidebar is the drawer, and Ctrl+B opens and closes that instead
// (Design/specs/14-fullscreen.md, "Atalhos"); the collapse is kept for the way out.
export type SidebarToggle = { open: boolean; toggle: () => void; show: () => void }

export function useSidebarToggle(fullscreen: boolean, drawer: Drawer): SidebarToggle {
  const [open, setOpen] = useState(true)
  const toggle = useCallback(() => setOpen((value) => !value), [])
  useNarrowCollapse(setOpen)
  const toggleDrawer = drawer.open ? drawer.close : drawer.show
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!isToggleKey(event)) return
      event.preventDefault()
      if (fullscreen) toggleDrawer()
      else toggle()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [fullscreen, toggle, toggleDrawer])
  const show = useCallback(() => setOpen(true), [])
  return { open, toggle, show }
}
