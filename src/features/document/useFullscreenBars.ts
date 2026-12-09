import { useEffect, useState } from 'react'

const HIDE_AFTER_MS = 4000

export type FullscreenBars = {
  /** Header and toolbar are over the document (only meaningful in fullscreen). */
  shown: boolean
  show: () => void
  hide: () => void
  /** The pointer is over the header or the toolbar. */
  setHovered: (hovered: boolean) => void
}

// Header and toolbar over the document in fullscreen (Design/specs/14-fullscreen.md,
// "Barras do Folio").
export function useFullscreenBars(fullscreen: boolean, menuOpen: boolean): FullscreenBars {
  const [shown, setShown] = useState(false)
  const [hovered, setHovered] = useState(false)
  const [was, setWas] = useState(fullscreen)
  if (was !== fullscreen) {
    // Entering or leaving fullscreen starts with the bars away.
    setWas(fullscreen)
    setShown(false)
    setHovered(false)
  }
  useEffect(() => {
    if (!shown || menuOpen || hovered) return
    const timer = setTimeout(() => setShown(false), HIDE_AFTER_MS)
    return () => clearTimeout(timer)
  }, [shown, menuOpen, hovered])
  return { shown, show: () => setShown(true), hide: () => !menuOpen && setShown(false), setHovered }
}
