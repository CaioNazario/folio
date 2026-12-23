import { type MouseEvent, useEffect, useMemo, useRef, useState } from 'react'
import { annotationAt, paintAnnotations } from './annotationPaint'
import { type Passage, readSelection } from './passage'
import type { Annotations } from './useAnnotations'
import type { Mounted } from './useBookShadow'

export type BalloonTarget = { rect: DOMRect } & ({ kind: 'selection'; passage: Passage } | { kind: 'mark'; id: string })

// A touch selection sends no pointerup: it is read once it settles.
const SETTLE_MS = 400

function listen(listeners: Record<string, (event: Event) => unknown>): () => void {
  const entries = Object.entries(listeners)
  entries.forEach(([name, listener]) => document.addEventListener(name, listener))
  return () => entries.forEach(([name, listener]) => document.removeEventListener(name, listener))
}

// Calls `read` when a selection made on the chapter may be ready: on release,
// on Shift + a key, or once a touch selection settles. Only a drag that began
// on the chapter selects from it (`press`). Returns how to stop.
function watchSelection(content: HTMLElement, read: () => void): () => void {
  let press: 'chapter' | 'outside' | null = null
  let timer: number | undefined
  const later = (delay: number) => {
    window.clearTimeout(timer)
    timer = window.setTimeout(read, delay)
  }
  const listeners = {
    pointerdown: (event: Event) => (press = event.composedPath().includes(content) ? 'chapter' : 'outside'),
    pointerup: () => (press === 'chapter' && later(0), (press = null)),
    pointercancel: () => (press = null),
    keyup: (event: Event) => (event as KeyboardEvent).shiftKey && later(0),
    selectionchange: () => !press && later(SETTLE_MS),
  }
  const stop = listen(listeners)
  return () => {
    window.clearTimeout(timer)
    stop()
  }
}

function useSelectionWatch(mounted: Mounted | null, enabled: boolean, onSelect: (target: BalloonTarget) => void) {
  useEffect(() => {
    if (!mounted || !enabled) return
    return watchSelection(mounted.content, () => {
      const selected = readSelection(mounted.content)
      if (selected) onSelect({ kind: 'selection', ...selected })
    })
  }, [mounted, enabled, onSelect])
}

// What the balloon is open on. It closes when the chapter or the column width
// changes, and closing saves a note still being typed.
function useBalloonTarget(mounted: Mounted | null, layoutKey: number, flush: () => void) {
  const [target, setTarget] = useState<BalloonTarget | null>(null)
  const [drawn, setDrawn] = useState({ mounted, layoutKey })
  if (drawn.mounted !== mounted || drawn.layoutKey !== layoutKey) {
    setDrawn({ mounted, layoutKey })
    setTarget(null)
  }
  useEffect(() => {
    if (!target) flush()
  }, [target, flush])
  return [target, setTarget] as const
}

// A link or button under the pointer keeps its own click, even when marked.
function onControlOfBook(event: MouseEvent): boolean {
  const origin = event.nativeEvent.composedPath()[0]
  return origin instanceof Element && origin.closest('a[href], button') !== null
}

// Paints the chapter's annotations and answers the pointer on its page.
export function useAnnotationBalloon(annotations: Annotations, mounted: Mounted | null, layoutKey: number) {
  const { items, enabled, flush } = annotations
  const [target, setTarget] = useBalloonTarget(mounted, layoutKey, flush)
  const openAtPress = useRef(false)
  const here = useMemo(() => items.filter((item) => item.chapter === mounted?.chapter), [items, mounted])
  useEffect(() => (mounted ? paintAnnotations(mounted.content, here) : undefined), [mounted, here])
  useSelectionWatch(mounted, enabled, setTarget)
  const onPointerDown = () => {
    openAtPress.current = target !== null
  }
  const claimClick = (event: MouseEvent) => {
    if (!mounted || onControlOfBook(event)) return false
    if (enabled && readSelection(mounted.content)) return true
    const mark = annotationAt(mounted.content, here, event.clientX, event.clientY)
    if (mark) setTarget({ kind: 'mark', ...mark })
    // True keeps the click from turning the page: it was about annotations.
    return mark !== null || openAtPress.current
  }
  return { target, setTarget, onPointerDown, claimClick }
}

export type AnnotationBalloonState = ReturnType<typeof useAnnotationBalloon>
