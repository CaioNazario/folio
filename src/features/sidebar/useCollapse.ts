import { useEffect, useState } from 'react'

// Length of the folder expand and collapse (Design/specs/03-sidebar.md,
// "Abrir e fechar pastas"). The CSS transition uses the same value.
export const COLLAPSE_MS = 320

// Keeps a folder's contents mounted while they animate: opening mounts them
// collapsed and expands them on the next frame; closing collapses them and
// unmounts them when the animation ends.
export function useCollapse(open: boolean) {
  const [shown, setShown] = useState(open)
  useEffect(() => {
    if (open) {
      const frame = requestAnimationFrame(() => setShown(true))
      return () => cancelAnimationFrame(frame)
    }
    const timer = setTimeout(() => setShown(false), COLLAPSE_MS)
    return () => clearTimeout(timer)
  }, [open])
  return { mounted: open || shown, expanded: open && shown }
}
