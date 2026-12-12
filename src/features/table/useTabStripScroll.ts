import { type CSSProperties, type RefObject, useEffect, useState } from 'react'

const FADE = 16
const DRAG_PX = 4

// A transparency mask: the ends with more tabs hidden fade out over 16px.
export function fadeMask(el: HTMLElement): CSSProperties {
  const left = el.scrollLeft > 0
  const right = el.scrollLeft + el.clientWidth < el.scrollWidth - 1
  if (!left && !right) return {}
  const mask = `linear-gradient(to right, ${left ? 'transparent' : 'black'}, black ${left ? FADE : 0}px, black calc(100% - ${right ? FADE : 0}px), ${right ? 'transparent' : 'black'})`
  return { maskImage: mask, WebkitMaskImage: mask }
}

// The vertical wheel scrolls the strip sideways.
function useWheel(strip: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const el = strip.current
    const onWheel = (event: WheelEvent) => {
      if (event.deltaX !== 0 || !el) return
      el.scrollLeft += event.deltaY
      event.preventDefault()
    }
    el?.addEventListener('wheel', onWheel, { passive: false })
    return () => el?.removeEventListener('wheel', onWheel)
  }, [strip])
}

type Drag = { x: number; left: number } | null

const listen = (el: HTMLElement, handlers: Record<string, (event: never) => void>, capture = false) => {
  for (const [name, handler] of Object.entries(handlers)) el.addEventListener(name, handler as EventListener, capture)
  return () => {
    for (const [name, handler] of Object.entries(handlers)) el.removeEventListener(name, handler as EventListener, capture)
  }
}

type DragState = { start: Drag; moved: boolean }

// The pointer handlers of a drag over `el`, sharing one state.
function dragHandlers(el: HTMLElement, state: DragState) {
  return {
    pointerdown: (event: PointerEvent) => {
      state.start = { x: event.clientX, left: el.scrollLeft }
      state.moved = false
    },
    pointermove: (event: PointerEvent) => {
      const { start } = state
      if (!start || Math.abs(event.clientX - start.x) < DRAG_PX) return
      state.moved = true
      el.scrollLeft = start.left - (event.clientX - start.x)
    },
    pointerup: () => (state.start = null),
    pointerleave: () => (state.start = null),
  }
}

// Dragging with the mouse scrolls the strip; a drag does not click the tab.
function attachDrag(el: HTMLElement): () => void {
  const state: DragState = { start: null, moved: false }
  const click = (event: MouseEvent) => {
    if (state.moved) event.stopPropagation()
    state.moved = false
  }
  const off = [listen(el, dragHandlers(el, state)), listen(el, { click }, true)]
  return () => off.forEach((remove) => remove())
}

function useDrag(strip: RefObject<HTMLElement | null>) {
  useEffect(() => (strip.current ? attachDrag(strip.current) : undefined), [strip])
}

// The mask follows the scroll and the size of the strip.
function useMask(strip: RefObject<HTMLElement | null>, deps: unknown[]) {
  const [style, setStyle] = useState<CSSProperties>({})
  useEffect(() => {
    const el = strip.current
    if (!el) return
    const update = () => setStyle(fadeMask(el))
    update()
    el.addEventListener('scroll', update)
    const observer = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(update)
    observer?.observe(el)
    return () => {
      el.removeEventListener('scroll', update)
      observer?.disconnect()
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [strip, ...deps])
  return style
}

// Scrolling of the sheet tab strip (Design/specs/15-tabela.md, "Abas"): wheel,
// drag, the fade at the ends and the open tab kept in view.
export function useTabStripScroll(strip: RefObject<HTMLElement | null>, current: number): CSSProperties {
  useWheel(strip)
  useDrag(strip)
  useEffect(() => {
    const open = strip.current?.querySelector('[aria-selected="true"]')
    open?.scrollIntoView?.({ inline: 'nearest', block: 'nearest' })
  }, [strip, current])
  return useMask(strip, [current])
}
