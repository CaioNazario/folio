import { useEffect, useRef, useState } from 'react'
import { type FontOption, topShowing } from './fontOptions'

// The scroll of a font list. `top` also follows the moves made from the
// keyboard, without waiting for the scroll event.
export function useListScroll(options: FontOption[], chosen: string | null, rowHeight: number) {
  const listRef = useRef<HTMLDivElement>(null)
  const revealed = useRef(false)
  const [top, setTop] = useState(0)
  const scrollTo = (next: number) => {
    setTop(next)
    if (listRef.current) listRef.current.scrollTop = next
  }
  // The chosen font is put in view once, when the families arrive: choosing
  // another one must not move the list.
  useEffect(() => {
    if (revealed.current || options.length === 1 || !listRef.current) return
    revealed.current = true
    const index = options.findIndex((option) => option.family === chosen)
    if (index > 0) listRef.current.scrollTop = topShowing(0, index, rowHeight)
  }, [options, chosen, rowHeight])
  return { listRef, top, setTop, scrollTo }
}
