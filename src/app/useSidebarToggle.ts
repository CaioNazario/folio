import { useCallback, useEffect, useState } from 'react'

const inTextField = (target: EventTarget | null) =>
  target instanceof Element && target.closest('input, textarea, [contenteditable="true"]') !== null

// Collapsing the sidebar (Design/specs/02-layout.md, "Recolher a sidebar"):
// not remembered, so every start shows it; Ctrl+B toggles it.
export function useSidebarToggle() {
  const [open, setOpen] = useState(true)
  const toggle = useCallback(() => setOpen((value) => !value), [])
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!event.ctrlKey || event.altKey || event.shiftKey || event.key.toLowerCase() !== 'b' || inTextField(event.target)) return
      event.preventDefault()
      toggle()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [toggle])
  return { open, toggle }
}
