import { type RefObject, useLayoutEffect } from 'react'

// Shows the room at the end of `scroller` only when what is in it scrolls
// without it. Measured without the room, so showing it cannot change the answer.
export function fitStageEnd(scroller: HTMLElement) {
  const room = scroller.querySelector<HTMLElement>(':scope > [data-stage-end]')
  room?.toggleAttribute('data-needed', scroller.scrollHeight - room.offsetHeight > scroller.clientHeight)
}

// Follows the scroller and what is in it, including what arrives later.
function watch(scroller: HTMLElement, room: Element): () => void {
  const resize = new ResizeObserver(() => fitStageEnd(scroller))
  const follow = () => {
    for (const element of [scroller, ...scroller.children]) if (element !== room) resize.observe(element)
    fitStageEnd(scroller)
  }
  const added = new MutationObserver(follow)
  added.observe(scroller, { childList: true })
  follow()
  return () => {
    resize.disconnect()
    added.disconnect()
  }
}

/** `at` is where the room was put, when it does not follow the content. */
export function useOverflows(room: RefObject<HTMLElement | null>, at?: number) {
  useLayoutEffect(() => {
    const node = room.current
    if (!node?.parentElement || typeof ResizeObserver === 'undefined') return
    return watch(node.parentElement, node)
  }, [room, at])
}
