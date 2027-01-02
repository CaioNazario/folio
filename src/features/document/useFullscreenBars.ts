import { useEffect, useRef, useState } from 'react'

const HIDE_AFTER_MS = 4000

export type FullscreenBars = {
  /** The header is over the document (only meaningful in fullscreen). */
  shown: boolean
  /** With the pointer that entered the strip, when one did. */
  show: (pointer?: Pointer) => void
  hide: () => void
  /** The pointer is over the header. */
  setHovered: (hovered: boolean) => void
}

type Pointer = { pointerType: string; pointerId: number }

// A finger that shows the header by entering the strip goes on to click what
// is now under it, the document: that click is not one to hide it. Another
// press is another finger, whose click counts.
function useShowingTap(fullscreen: boolean) {
  const tap = useRef<number | null>(null)
  useEffect(() => {
    if (!fullscreen) return
    const onPress = (event: PointerEvent) => {
      if (event.pointerId !== tap.current) tap.current = null
    }
    window.addEventListener('pointerdown', onPress, true)
    return () => window.removeEventListener('pointerdown', onPress, true)
  }, [fullscreen])
  const note = (pointer?: Pointer) => {
    if (pointer?.pointerType === 'touch') tap.current = pointer.pointerId
  }
  const take = () => {
    const showing = tap.current !== null
    tap.current = null
    return showing
  }
  return { note, take }
}

// Whether the header is shown and whether the pointer is on it. It goes away
// by itself after a while, unless a menu or the pointer holds it.
function useTimedShown(fullscreen: boolean, menuOpen: boolean) {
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
  return { shown, setShown, setHovered }
}

// The header over the document in fullscreen (Design/specs/14-fullscreen.md,
// "Cabeçalho por cima").
export function useFullscreenBars(fullscreen: boolean, menuOpen: boolean): FullscreenBars {
  const { shown, setShown, setHovered } = useTimedShown(fullscreen, menuOpen)
  const tap = useShowingTap(fullscreen)
  const show = (pointer?: Pointer) => {
    tap.note(pointer)
    setShown(true)
  }
  const hide = () => {
    if (!tap.take() && !menuOpen) setShown(false)
  }
  return { shown, show, hide, setHovered }
}
