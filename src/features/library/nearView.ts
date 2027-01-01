/** How far above and below the view a cover is already asked for: a small screen. */
const MARGIN = '600px 0px'

// The margin only grows the root: with the viewport as root, the area that
// scrolls the covers would clip them without it.
function scrollerOf(node: Element): Element | null {
  for (let parent = node.parentElement; parent; parent = parent.parentElement) {
    if (/auto|scroll/.test(getComputedStyle(parent).overflowY)) return parent
  }
  return null
}

/** Tells `report` each time `node` comes near the view or leaves it. */
export function watchNearView(node: Element, report: (near: boolean) => void): () => void {
  const observer = new IntersectionObserver((entries) => report(entries[entries.length - 1].isIntersecting), {
    root: scrollerOf(node),
    rootMargin: MARGIN,
  })
  observer.observe(node)
  return () => observer.disconnect()
}
