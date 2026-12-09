import { useCallback, useEffect, useState } from 'react'
import { useDrawer } from '@/components/ui/drawer-context'

const inTextField = (target: EventTarget | null) =>
  target instanceof Element && target.closest('input, textarea, [contenteditable="true"]') !== null

const isToggleKey = (event: KeyboardEvent) =>
  event.ctrlKey && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'b' && !inTextField(event.target)

// Collapsing the sidebar (Design/specs/02-layout.md, "Recolher a sidebar"):
// not remembered, so every start shows it; Ctrl+B toggles it. In fullscreen the
// sidebar is the drawer, and Ctrl+B opens and closes that instead
// (Design/specs/14-fullscreen.md, "Atalhos"); the collapse is kept for the way out.
export function useSidebarToggle(fullscreen: boolean) {
  const [open, setOpen] = useState(true)
  const drawer = useDrawer()
  const toggle = useCallback(() => setOpen((value) => !value), [])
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
  return { open, toggle }
}
