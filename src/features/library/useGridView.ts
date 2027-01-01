import { type Dispatch, type RefObject, type SetStateAction, useLayoutEffect, useRef, useState } from 'react'
import { followScroll } from './followScroll'
import { tellPlaced } from './placedScroll'
import type { GridMetrics } from './gridMetrics'
import { type KeptPlace, place, scrolled } from './gridPlace'
import type { Fast } from './scrollPace'

// Used until the element is measured: the reference window.
const FALLBACK = { width: 1042, viewport: 898 }

type View = { width: number; viewport: number; top: number; start: number; fast: Fast }

// The area that scrolls the Home. Looked up from the grid, as the grid can
// mount together with it, before a ref of the area is set.
const scrollerOf = (grid: HTMLElement) => grid.closest<HTMLElement>('[data-scroller]')

function measure(scroller: HTMLElement, grid: HTMLElement, fast: Fast): View {
  const top = scroller.getBoundingClientRect().top - grid.getBoundingClientRect().top
  return { width: grid.clientWidth || FALLBACK.width, viewport: scroller.clientHeight || FALLBACK.viewport, top, start: grid.offsetTop, fast }
}

const same = (a: View, b: View) => a.width === b.width && a.viewport === b.viewport && a.top === b.top && a.start === b.start && a.fast === b.fast

function watch(area: HTMLElement, list: HTMLElement, update: (event?: unknown) => void) {
  area.addEventListener('scroll', update, { passive: true })
  const observer = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(() => update())
  observer?.observe(area)
  observer?.observe(list)
  // The column of the page: it grows when something appears above the grid.
  if (list.parentElement) observer?.observe(list.parentElement)
  return () => {
    area.removeEventListener('scroll', update)
    observer?.disconnect()
  }
}

function follow(area: HTMLElement, list: HTMLElement, setView: Dispatch<SetStateAction<View | null>>) {
  const draw = (fast: Fast) => {
    const next = measure(area, list, fast)
    setView((old) => (old && same(old, next) ? old : next))
  }
  const { update, stop } = followScroll(area, draw)
  update()
  const unwatch = watch(area, list, update)
  return () => {
    stop()
    unwatch()
  }
}

// The part of the grid in sight, followed as the area scrolls and resizes
// (window, sidebar collapsed). Null until measured.
export function useGridView(grid: RefObject<HTMLElement | null>): View | null {
  const [view, setView] = useState<View | null>(null)
  useLayoutEffect(() => {
    const list = grid.current
    const area = list && scrollerOf(list)
    if (!list || !area) return
    return follow(area, list, setView)
  }, [grid])
  return view
}

// Keeps the reader's place: puts the area back once the grid has its height, and
// on the same document when the layout changes. A scroll set by hand is only told
// after the next paint: the view hears of it at once, so no empty frame shows.
export function useKeptPlace(grid: RefObject<HTMLElement | null>, keptRef: RefObject<KeptPlace>, metrics: GridMetrics | null, start: number | undefined) {
  const mounting = useRef(true)
  useLayoutEffect(() => {
    const list = grid.current
    const area = list && scrollerOf(list)
    if (!list || !area || !metrics) return
    const before = area.scrollTop
    keptRef.current = place(area, list, keptRef.current, metrics, mounting.current)
    mounting.current = false
    tellPlaced(area, area.scrollTop !== before)
    const remember = () => (keptRef.current = scrolled(area, list, keptRef.current, metrics))
    // Captured, so that it runs before the view draws on the same scroll: a new
    // width or start found there would put the area back at the old place.
    area.addEventListener('scroll', remember, { capture: true, passive: true })
    return () => area.removeEventListener('scroll', remember, { capture: true })
  }, [grid, keptRef, metrics, start])
}
