import { type RefObject, useCallback, useLayoutEffect, useRef, useSyncExternalStore } from 'react'
import { fontsInUse, subscribeBeforeFontChange, subscribeFontChoices } from '@/features/preferences/fonts'

export function scrollFraction(element: HTMLElement): number {
  const range = element.scrollHeight - element.clientHeight
  return range > 0 ? Math.min(1, element.scrollTop / range) : 0
}

// The text can grow without scrolling (a zoom, a resize, an image that
// arrives): what a change of fonts has to keep is read from the screen.
function useReadBeforeChange(pageRef: RefObject<HTMLElement | null>, keep: (fraction: number) => void) {
  useLayoutEffect(
    () =>
      subscribeBeforeFontChange(() => {
        const page = pageRef.current
        // Nothing to scroll yet: the fraction to restore stays.
        if (page && page.scrollHeight > page.clientHeight) keep(scrollFraction(page))
      }),
    [pageRef, keep],
  )
}

// Scrolls to the fraction read when the text appears, and when a change of
// fonts reflows it.
function useRestore(pageRef: RefObject<HTMLElement | null>, read: RefObject<number>) {
  const fonts = useSyncExternalStore(subscribeFontChoices, fontsInUse)
  useLayoutEffect(() => {
    let current = true
    const restore = () => {
      const page = pageRef.current
      if (current && page && read.current) page.scrollTop = read.current * (page.scrollHeight - page.clientHeight)
    }
    restore()
    // A web font the new choice asks for arrives after that first pass.
    document.fonts?.ready.then(restore)
    return () => {
      current = false
    }
  }, [pageRef, read, fonts])
}

/**
 * Keeps the element of `pageRef` at the fraction read, from `initial`, across
 * the reflows of a font change. Returns how to tell it the fraction after a
 * scroll.
 */
export function useKeptScroll(pageRef: RefObject<HTMLElement | null>, initial: number) {
  const read = useRef(initial)
  useRestore(pageRef, read)
  const keep = useCallback((fraction: number) => {
    read.current = fraction
  }, [])
  useReadBeforeChange(pageRef, keep)
  return keep
}
