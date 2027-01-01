import { type FocusEvent, type UIEvent, useLayoutEffect, useRef, useState } from 'react'

// A menu of thousands of checkboxes takes most of a second to draw.
const BLOCK = 100
// How close to the end, in pixels scrolled or in fields, asks for more.
const NEAR_PX = 200
const NEAR_FIELDS = 5

const scrolledToEnd = (list: HTMLElement) => list.scrollTop > 0 && list.scrollHeight - list.scrollTop - list.clientHeight < NEAR_PX

// A list no taller than the window may not fill its menu, and then there is
// nothing to scroll. The menu's own height is only known after it is placed.
const isShort = (list: HTMLElement) => list.scrollHeight > 0 && list.scrollHeight <= window.innerHeight

const focusedNearEnd = ({ currentTarget, target }: FocusEvent<HTMLElement>) => {
  const fields = [...currentTarget.querySelectorAll('input')]
  return fields.indexOf(target as HTMLInputElement) >= fields.length - NEAR_FIELDS
}

// What makes a list ask for `more`.
const askingForMore = (more: () => void) => ({
  onScroll: ({ currentTarget }: UIEvent<HTMLElement>) => {
    if (scrolledToEnd(currentTarget)) more()
  },
  onFocus: (event: FocusEvent<HTMLElement>) => {
    if (focusedNearEnd(event)) more()
  },
})

/**
 * How many of `total` lines a list shows: a block, and one more each time the
 * scroll or the focus gets near its end. `restart` goes back to the first.
 */
export function useBlocks(total: number) {
  const ref = useRef<HTMLDivElement>(null)
  const [limit, setLimit] = useState(BLOCK)
  const more = () => {
    if (limit < total) setLimit(limit + BLOCK)
  }
  useLayoutEffect(() => {
    if (ref.current && isShort(ref.current)) more()
  })
  const restart = () => {
    setLimit(BLOCK)
    ref.current?.scrollTo?.({ top: 0 })
  }
  return { limit, restart, listProps: { ref, ...askingForMore(more) } }
}
