import { useEffect, useState } from 'react'

const FLASH_MS = 1200

// True for a moment after the zoom changes, however it was changed; not when
// the buttons first appear.
export function useZoomFlash(zoom: number): boolean {
  const [seen, setSeen] = useState(zoom)
  const [flashing, setFlashing] = useState(false)
  if (seen !== zoom) {
    setSeen(zoom)
    setFlashing(true)
  }
  useEffect(() => {
    if (!flashing) return
    const timer = setTimeout(() => setFlashing(false), FLASH_MS)
    return () => clearTimeout(timer)
  }, [flashing, seen])
  return flashing
}
