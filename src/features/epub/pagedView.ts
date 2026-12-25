import { type Geometry, pageOffset, pageOfLeft } from './geometry'

// The element with this id inside the chapter (ids are read by hand: they may hold any character).
export function findAnchor(content: HTMLElement, id: string): Element | null {
  return Array.from(content.querySelectorAll('[id]')).find((element) => element.id === id) ?? null
}

// The page of a paginated chapter that holds the anchor; the first one when it is missing.
export function anchorPage(content: HTMLElement, id: string, pages: number, geometry: Geometry): number {
  const element = findAnchor(content, id)
  if (!element) return 0
  const left = element.getBoundingClientRect().left - content.getBoundingClientRect().left
  return pageOfLeft(left, pages, geometry)
}

// Turning a page moves the columns; nothing else changes.
export function showPage(content: HTMLElement, page: number, geometry: Geometry) {
  content.style.transform = `translateX(${-pageOffset(page, geometry)}px)`
}

// Out of the columns, no page is turned: the shift of the last one would hide the text.
export function clearPage(content: HTMLElement) {
  content.style.transform = ''
}
